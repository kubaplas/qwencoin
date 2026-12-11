// The Qwencoin page: a visitor buys QWC with CSPR at the contract's price.
// Everything contract-specific lives here; casper.ts and network.ts stay as they are.
import {
  AccountInfo,
  QwencoinErrors,
  QwencoinWasmClient,
  TransactionResult,
} from "contract-client";
import {
  Casper,
  MOTES_PER_CSPR,
  currentAccount,
  describeReadError,
  parseCspr,
  send,
  short,
  startCasper,
} from "./casper";
import { NETWORK, addressUrl, contractUrl, transactionUrl } from "./network";
import { Storage, addressOf, keyOf, openStorage } from "./reader";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

let casper: Casper;
let contract: QwencoinWasmClient;
let storage: Storage;
/** The stored minting price: raw QWC per 1 CSPR, and the token's decimals. */
let rateRaw = 0n;
let decimals = 12;

const unit = () => 10n ** BigInt(decimals);

/** Raw QWC as whole QWC, trailing zeros of the fraction trimmed. */
function formatQwc(raw: bigint): string {
  const u = unit();
  const whole = (raw / u).toLocaleString("en-US");
  const frac = (raw % u)
    .toString()
    .padStart(Number(decimals), "0")
    .replace(/0+$/, "");
  return frac ? `${whole}.${frac}` : whole;
}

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

/** Reads the contract and draws it. Called at start, on sign-in and after every transaction. */
async function refresh() {
  // The token's decimals, so raw amounts below are turned into whole QWC.
  try {
    const d = await storage.read("token.decimals");
    if (d !== null) decimals = Number(d);
  } catch (e) {
    setStatus(describeReadError("the token decimals", e), "err");
  }
  // The minting price: raw QWC per 1 CSPR (`tokens_per_cspr`).
  try {
    const rate = await storage.read("tokens_per_cspr");
    rateRaw = rate === null ? 0n : BigInt(rate);
    $("price").textContent =
      rateRaw > 0n ? `${formatQwc(rateRaw)} QWC per 1 CSPR` : "Price not set";
  } catch (e) {
    setStatus(describeReadError("the minting price", e), "err");
  }
  // The total supply (`token.total_supply`).
  try {
    const supply = await storage.read("token.total_supply");
    $("supply").textContent = supply === null ? "–" : formatQwc(BigInt(supply));
  } catch (e) {
    setStatus(describeReadError("the total supply", e), "err");
  }
  // The admin (`ownable.owner`, an Option read as `Key::Account(...)` or `None`).
  try {
    const admin = addressOf(await storage.read("ownable.owner"));
    const link = $<HTMLAnchorElement>("admin-link");
    if (admin) {
      link.textContent = short(admin);
      const url = addressUrl(admin);
      if (url) link.href = url;
    } else {
      link.textContent = "–";
      link.removeAttribute("href");
    }
  } catch (e) {
    setStatus(describeReadError("the admin", e), "err");
  }
  // Your QWC balance (`token.balances` keyed by your account), when signed in.
  const account = currentAccount();
  if (account) {
    try {
      const balance = await storage.read("token.balances", keyOf(account.address.value));
      $("your-balance").textContent = balance === null ? "0" : formatQwc(BigInt(balance));
    } catch (e) {
      setStatus(describeReadError("your QWC balance", e), "err");
    }
  } else {
    $("your-balance").textContent = "–";
  }
  updatePreview();
}

/** The visitor signed in, switched account or signed out (`null`). */
function onAccount(_account: AccountInfo | null) {
  if (storage) refresh().catch(console.error);
}

/** The CSPR amount typed into the form, in motes; null when not a number. */
function typedMotes(): bigint | null {
  const match = /^(\d+)(?:[.,](\d{1,9}))?$/.exec(
    $<HTMLInputElement>("cspr-amount").value.trim(),
  );
  if (!match) return null;
  return BigInt(match[1]) * MOTES_PER_CSPR + BigInt((match[2] ?? "").padEnd(9, "0"));
}

/** "You receive …" under the form: the contract's own arithmetic, on the typed amount. */
function updatePreview() {
  const out = $("receive");
  const motes = typedMotes();
  if (motes === null || motes === 0n || rateRaw === 0n) {
    out.textContent = "—";
    return;
  }
  // Raw QWC = motes × raw QWC per CSPR / motes per CSPR.
  out.textContent = `${formatQwc((motes * rateRaw) / MOTES_PER_CSPR)} QWC`;
}

/** Turns a failed transaction into a sentence. */
function describeError(result: TransactionResult): string {
  switch (result.errorCode) {
    case QwencoinErrors.ZeroPayment:
      return "You have to pay CSPR to mint — enter an amount above 0.";
    case QwencoinErrors.ZeroAmount:
      return "That payment is too small to mint any QWC at the current price.";
    case QwencoinErrors.AmountOverflow:
      return "That payment is too large for the contract's arithmetic.";
    case QwencoinErrors.NotInitialized:
      return "The minting price is not set yet.";
    case QwencoinErrors.CallerNotTheOwner:
      return "Only the admin can change the price.";
    default:
      return result.error ?? "The transaction failed.";
  }
}

function onTransaction(state: "sent" | "done" | "failed", result: TransactionResult) {
  const link = result.txHash ? transactionUrl(result.txHash) : undefined;
  if (state === "sent") setStatus("Transaction sent, waiting for the network…", "", link);
  if (state === "failed") setStatus(describeError(result), "err", link);
  if (state === "done") {
    setStatus("Done — your QWC balance updated.", "ok", link);
    refresh().catch(console.error);
  }
}

/**
 * Runs a state-changing call. Asks the user to connect first (the same wallet dialog as the top
 * bar's sign-in); the wallet then shows the transaction for approval.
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

async function onMint() {
  const input = $<HTMLInputElement>("cspr-amount");
  const motes = typedMotes();
  if (motes === null) {
    setStatus("Enter the CSPR amount as a number, e.g. 2.5.", "err");
    return;
  }
  if (motes === 0n) {
    setStatus("Enter an amount above 0.", "err");
    return;
  }
  const amount = parseCspr(input.value);
  if (amount === null) {
    setStatus("Enter the CSPR amount as a number, e.g. 2.5.", "err");
    return;
  }
  // 13 CSPR ceiling: a mint consumed 6.2 CSPR on testnet; a quarter of the unused part comes back.
  await transact(() => send(13, () => contract.mint(amount)));
}

async function main() {
  casper = await startCasper("Qwencoin — mint QWC for CSPR", { onAccount, onTransaction });
  const info = casper.contracts.get("Qwencoin");
  contract = new QwencoinWasmClient(casper.client, info.address);
  storage = await openStorage("Qwencoin", info.package_hash);

  $("network-tag").textContent = NETWORK.label;
  const link = $<HTMLAnchorElement>("contract-link");
  link.textContent = short(info.package_hash);
  const url = contractUrl(info.package_hash);
  if (url) link.href = url;

  const form = $<HTMLFormElement>("mint-form");
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    onMint().catch(console.error);
  });
  $<HTMLInputElement>("cspr-amount").addEventListener("input", updatePreview);

  // A read that fails is not a failed start: the page and the wallet bar still work.
  await refresh().catch((e) => {
    console.error(e);
    setStatus(describeReadError("the contract", e), "err");
  });
}

main().catch((e) => {
  console.error(e);
  setStatus(`Could not start: ${e}`, "err");
});