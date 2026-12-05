// The page of the dapp. Everything specific to the contracts lives in this file; casper.ts and
// network.ts stay as they are.
import {
  AccountInfo,
  Address,
  QwenCoinErrors,
  QwenCoinWasmClient,
  TransactionResult,
  U256,
  U512,
} from "contract-client";
import { Casper, currentAccount, formatCspr, parseCspr, prepareRead, send, short, startCasper } from "./casper";
import { NETWORK_NAME, accountUrl, contractUrl, transactionUrl } from "./network";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

/** Gas ceilings in CSPR: roughly twice what the calls consumed on testnet (buy 6.5, withdraw 2.7,
 * set_price/pause/unpause 0.3). Three quarters of the unused part is refunded. */
const GAS_BUY = 15;
const GAS_ADMIN = 10;

let casper: Casper;
let contract: QwenCoinWasmClient;
let contractAddress: Address;
let priceMotes = 0n; // price of one whole QWEN, in motes
let decimals = 9;

function setStatus(text: string, kind: "" | "ok" | "err" = "", link?: string) {
  const status = $("status");
  status.className = kind;
  status.textContent = text;
  if (link) {
    const a = document.createElement("a");
    a.href = link;
    a.target = "_blank";
    a.rel = "noopener noreferrer";
    a.textContent = " View in the explorer";
    status.append(a);
  }
}

/** Base units (9 decimals) -> "12.5 QWEN", truncated, without floating point. */
function fmtTokens(baseUnits: bigint): string {
  const unit = 10n ** BigInt(decimals);
  const whole = baseUnits / unit;
  const frac = (baseUnits % unit).toString().padStart(decimals, "0").replace(/0+$/, "");
  return frac ? `${whole}.${frac} QWEN` : `${whole} QWEN`;
}

/** Motes -> "12.50 CSPR" for a U256 (the price and supply are U256). */
const fmtCsprU256 = (motes: U256, precision = 2) =>
  `${motes.formatter(9).fmtWithPrecision(precision)} CSPR`;

/**
 * odra-core 2.11.0 formats addresses as `entity-account-…` / `entity-contract-…` (the
 * casper-client EntityAddr form), but its parser only accepts the casper-types prefixes
 * `account-hash-…` / `hash-…`, so a string taken from `.value` fails to parse back. Normalize
 * the two forms before handing a string to `new Address(...)`.
 */
function toAddress(value: string): Address {
  const normalized = value
    .replace(/^entity-account-/, "account-hash-")
    .replace(/^entity-contract-/, "hash-");
  return new Address(normalized);
}

/** Reads the contract and draws it. Called at start and after every successful transaction.
 *
 * Each read fails on its own: the state getters are simulated through the Odra speculative RPC
 * proxy, while the collected CSPR comes from a plain state query (`client.getBalance`) that the
 * regular RPC proxy serves — so one outage does not blank the whole card. */
async function refresh() {
  prepareRead();
  const [price, supply, paused, owner, pot] = await Promise.allSettled([
    contract.getPrice(),
    contract.totalSupply(),
    contract.isPaused(),
    contract.getOwner(),
    casper.client.getBalance(contractAddress),
  ]);
  const ok = <T>(r: PromiseSettledResult<T>): T | null => (r.status === "fulfilled" ? r.value : null);
  const price_ = ok(price);
  const supply_ = ok(supply);
  const paused_ = ok(paused);
  const owner_ = ok(owner);
  const pot_ = ok(pot);

  if (price_) priceMotes = price_.toBigInt();
  $("price").textContent = price_ ? fmtCsprU256(price_) : "…";
  $("supply").textContent = supply_ ? fmtTokens(supply_.toBigInt()) : "…";
  $("pot").textContent = pot_ ? formatCspr(pot_) : "…";
  $("paused").textContent = paused_ === null ? "…" : paused_ ? "paused" : "open";

  const account = currentAccount();
  const isAdmin = !!account && owner_ !== null && owner_.value === account.address.value;
  $("admin-card").hidden = !isAdmin;
  $("buy-hint").textContent = isAdmin
    ? "You are the owner: the price and the pause switch are in the Admin card."
    : price_
      ? `1 QWEN costs ${fmtCsprU256(price_)}. Deposits below one QWEN are refused.`
      : "1 QWEN costs … — the price read is unavailable right now.";

  if (account) {
    let balance: U512 | null = null;
    try {
      balance = await contract.balanceOf(toAddress(account.address.value));
    } catch {
      // An address form the client cannot parse: show the hint instead of failing the refresh.
    }
    $("balance").textContent = balance
      ? `Your QWEN balance: ${fmtTokens(balance.toBigInt())}`
      : "Your QWEN balance: … (read unavailable)";
  } else {
    $("balance").textContent = "Your QWEN balance: … (connect a wallet)";
  }
  updateBuyHint();
}

function onAccount(account: AccountInfo | null) {
  const link = $<HTMLAnchorElement>("account");
  link.textContent = account ? short(account.publicKey) : "";
  if (account) link.href = accountUrl(account.publicKey);
  $("connect").hidden = !!account;
  $("disconnect").hidden = !account;
  refresh().catch(console.error);
}

/** Turns a failed transaction into a sentence. Map the contract's error codes here. */
function describeError(result: TransactionResult): string {
  switch (result.errorCode) {
    case QwenCoinErrors.InsufficientDeposit:
      return "Your deposit is below the price of one QWEN — send at least the price.";
    case QwenCoinErrors.ZeroPrice:
      return "The price cannot be zero.";
    case QwenCoinErrors.InsufficientContractBalance:
      return "The contract holds less CSPR than the withdrawal.";
    case QwenCoinErrors.TokenAmountOverflow:
      return "The token amount did not fit — ask the contract owner.";
    case QwenCoinErrors.PriceNotSet:
      return "The price is not set.";
    case QwenCoinErrors.CallerNotTheOwner:
      return "Only the contract owner can do this.";
    case QwenCoinErrors.OwnerNotSet:
      return "The contract has no owner set.";
    case QwenCoinErrors.PausedRequired:
      return "Buying is already paused.";
    case QwenCoinErrors.UnpausedRequired:
      return "Buying is already open.";
    case QwenCoinErrors.InsufficientBalance:
      return "Not enough tokens for that transfer.";
    case QwenCoinErrors.InsufficientAllowance:
      return "The spender's allowance is too low.";
    default:
      return result.error ?? "The transaction failed.";
  }
}

function onTransaction(state: "sent" | "done" | "failed", result: TransactionResult) {
  const link = result.txHash ? transactionUrl(result.txHash) : undefined;
  if (state === "sent") setStatus("Transaction sent, waiting for the network…", "", link);
  if (state === "failed") setStatus(describeError(result), "err", link);
  if (state === "done") {
    setStatus("Done.", "ok", link);
    refresh().catch(console.error);
  }
}

/**
 * Runs a state-changing call, e.g. `transact(() => send(10, () => contract.doSomething(arg)))`.
 * Asks the user to connect first; the wallet then shows the transaction for approval.
 */
export async function transact(call: () => Promise<TransactionResult>) {
  if (!currentAccount()) {
    await casper.client.signIn();
    return;
  }
  try {
    setStatus("Confirm the transaction in your wallet…");
    const result = await call();
    if (result.isCancelled) setStatus("Cancelled.");
  } catch (e) {
    setStatus(String(e), "err");
  }
}

/** Live "X CSPR buys Y QWEN" hint under the buy form. */
function updateBuyHint() {
  const amount = parseCspr($<HTMLInputElement>("amount").value);
  const hint = $("buy-hint");
  if (!amount || priceMotes === 0n) return;
  const unit = 10n ** BigInt(decimals);
  const tokens = (amount.toBigInt() * unit) / priceMotes;
  hint.textContent = `${$<HTMLInputElement>("amount").value} CSPR buys ${fmtTokens(tokens)} at the current price.`;
}

async function main() {
  $("network").textContent = NETWORK_NAME;
  casper = await startCasper("QwenCoin — buy QWEN with CSPR", { onAccount, onTransaction });
  const info = casper.contracts.get("QwenCoin");
  contract = new QwenCoinWasmClient(casper.client, info.address);
  contractAddress = info.address;

  const link = $<HTMLAnchorElement>("contract-link");
  link.textContent = short(info.package_hash);
  link.href = contractUrl(info.package_hash);

  $("connect").addEventListener("click", () => casper.client.signIn());
  $("disconnect").addEventListener("click", () => casper.client.signOut());

  // Buy: deposit CSPR, receive QWEN at the current price.
  $("buy-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const amount = parseCspr($<HTMLInputElement>("amount").value);
    if (!amount) {
      setStatus("Enter an amount in CSPR, e.g. 25", "err");
      return;
    }
    transact(() => send(GAS_BUY, () => contract.buy(amount)));
  });
  $("amount").addEventListener("input", updateBuyHint);

  // Admin: price, pause, withdraw — visible only to the contract owner.
  $("price-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const amount = parseCspr($<HTMLInputElement>("new-price").value);
    if (!amount) {
      setStatus("Enter the new price in CSPR, e.g. 10", "err");
      return;
    }
    const newPrice = U256.fromBigInt(amount.toBigInt());
    transact(() => send(GAS_ADMIN, () => contract.setPrice(newPrice)));
  });
  $("pause-button").addEventListener("click", () => transact(() => send(GAS_ADMIN, () => contract.pause())));
  $("unpause-button").addEventListener("click", () => transact(() => send(GAS_ADMIN, () => contract.unpause())));
  $("withdraw-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const to = $<HTMLInputElement>("withdraw-to").value.trim();
    const amount = parseCspr($<HTMLInputElement>("withdraw-amount").value);
    if (!to || !amount) {
      setStatus("Enter the recipient account hash and an amount in CSPR", "err");
      return;
    }
    const recipient = toAddress(to);
    transact(() => send(GAS_ADMIN, () => contract.withdraw(recipient, amount)));
  });

  // Token identity never changes; read it once. A failed read (e.g. the RPC proxy being down)
  // must not stop the page: the static defaults stay, and the status line reports the error.
  try {
    const [name, symbol] = await Promise.all([contract.name(), contract.symbol()]);
    decimals = await contract.decimals();
    $("token-name").textContent = name;
    $("token-symbol").textContent = symbol;
  } catch (e) {
    console.error(e);
  }

  await refresh().catch((e) => {
    console.error(e);
    setStatus(`Contract state unavailable: ${e}`, "err");
  });
}

main().catch((e) => {
  console.error(e);
  setStatus(`Could not start: ${e}`, "err");
});