# QwenCoin — guide

A CEP-18 token (**QwenCoin**, **QWEN**, 9 decimals) sold against CSPR deposits on the Casper
Network, built with [Odra](https://odra.dev) 2.11. Anyone deposits CSPR at the contract's fixed
price and receives tokens; the owner (deployer key) sets the price, pauses buying and withdraws
the collected CSPR. A web app at the address below lets anyone buy with a wallet.

| | |
| --- | --- |
| Web app (testnet) | <https://kubaplas.github.io/qwencoin/testnet/> |
| Contract (testnet) | <https://testnet.cspr.live/contract-package/4e0e57e167b6a92e90956f6f9b2735b2cd98089c2d15f47d2aea0dd469063617> |
| Tradable on | <https://testnet.cspr.trade> (QWEN/CSPR pool, opened with the deployer) |
| Network | Casper testnet (`casper-test`), node `https://node.testnet.casper.network` |
| CSPR.click app id | `c0ec1653-18b0-45aa-bdb7-1bbeefac` (registered for domain `kubaplas.github.io`, testnet) |
| Repo | <https://github.com/kubaplas/qwencoin> (public; `keys/` and `*.env` are git-ignored) |

## The contract

`src/token.rs` — module `token`, struct `QwenCoin` (`Odra.toml` fqn `token::QwenCoin`, wasm
`QwenCoin.wasm`). Submodules: `Ownable`, `Pauseable`, `Cep18` (CEP-18 transfers, allowances).

- **Price** — `Var<U256>` in motes per *whole* token. `buy()` mints `paid * 10^decimals / price`
  tokens (floor; the remainder stays in the contract). A deposit below one token's price reverts.
- **Constructor args** — name, symbol, decimals, initial supply (minted to deployer, default 0),
  price (default 10 CSPR/token). Set per deployment with `QWENCOIN_PRICE_MOTES` and
  `QWENCOIN_INITIAL_SUPPLY` (see `bin/cli.rs`).
- **Admin** — the deployer key: `set_price`, `pause`/`unpause`, `withdraw(to, amount)`;
  ownership transfers with `transfer_ownable(new_owner)`. `renounce_ownership` is deliberately
  not delegated (the contract pays its owner).
- **Errors** 1–5: `InsufficientDeposit`, `ZeroPrice`, `InsufficientContractBalance`,
  `TokenAmountOverflow`, `PriceNotSet` — clear of the odra-modules ranges (access 20000+,
  security 21000+, cep18 60001+).
- **Events** — `Bought{buyer, cspr_amount, tokens}`, `PriceChanged{old_price, new_price}`,
  `CsprWithdrawn{to, amount}`.
- **Upgradable** — deployed with `InstallConfig::upgradable` via `load_or_deploy_with_cfg`, so a
  new version can replace it (same fqn). Gas budget `cspr!(410)`: the CasperVM `gas_costs` test
  measures the install at 337.44 CSPR, plus ~20% headroom.

## Tests

The specification is `tests/features/qwencoin.feature` — 10 scenarios, 71 steps, green on both
backends:

```bash
cargo odra test            # OdraVM (in-memory, fast, no wasm)
cargo odra test -b casper  # CasperVM (builds wasm, runs the same scenarios)
ODRA_BACKEND=casper cargo test gas_costs -- --nocapture   # gas report per entry point
```

Unit tests in `src/token.rs`: `gas_costs`, `buy_mints_floor_of_deposit_over_price`,
`deposit_below_one_token_reverts`, `only_owner_changes_price_and_withdraws`,
`paused_buying_is_refused`.

## Testnet deployment (done)

| | |
| --- | --- |
| Package | `contract-package-4e0e57e167b6a92e90956f6f9b2735b2cd98089c2d15f47d2aea0dd469063617` |
| Install tx | <https://testnet.cspr.live/transaction/a505616382d5edb64beb237803c47a98bd4bbf0bfe534c8192071f7e4820e0f7> |
| Price | 10 CSPR per QWEN (10 000 000 000 motes) |
| Proven on-chain | buy 25 CSPR → 2.5 QWEN (6.51 CSPR gas); withdraw 20 CSPR; buy 75 CSPR → 7.5 QWEN |

Measured gas (CasperVM): install 337.4, buy 6.5, set_price/pause/unpause ~0.3, withdraw 2.7,
add_liquidity ~438 CSPR. Deployer funded with 5 000 test CSPR from the faucet; ~4 100 left.

Re-deploy or upgrade:

```bash
ODRA_CASPER_LIVENET_ENV=testnet cargo run --bin qwencoin_cli -- deploy   # idempotent
```

## Accounts

See `ACCOUNTS.md` — deployer (admin) and the reader key used by the web app's simulated reads
(funded with 2.5 CSPR). Secret keys live in `keys/` (git-ignored, mode 600); the reader key is
public because it ships inside the web client's wasm.

## Web app

`web/` — Vite + TypeScript, generated client in `qwencoin_client/` (git-ignored `pkg-web/`).

- Page: token state (price, supply, collected CSPR, paused), a buy form with a live "X CSPR buys
  Y QWEN" hint, and an admin card (price / pause / withdraw) that appears only for the owner.
- Reads run through the Odra **speculative RPC proxy** (`testnet-speculative-rpc.odra.dev`) with
  the funded reader account; writes go through CSPR.click wallets.
- Gas ceilings in `src/main.ts` are ~2× the measured costs (buy 15, admin 10 CSPR); three
  quarters of the unused part is refunded.

```bash
cd web && npm install && npm run dev     # localhost — uses the template's dev app id
npm run build                            # type-check + production build
~/.config/opencode/skills/odra/web-app/scripts/sync-contracts.sh   # refresh deployed addresses
~/.config/opencode/skills/odra/web-app/scripts/check-reads.mjs QwenCoin name symbol getPrice getOwner isPaused totalSupply contractBalance
```

## CSPR.trade pool (done)

Pool opened with **10 QWEN + 100 CSPR** (10 CSPR per QWEN — the same price the contract sells
at), so the two markets agree and no free arbitrage exists between them.

```bash
ODRA_CASPER_LIVENET_ENV=testnet cargo run --bin qwencoin_cli -- scenario list_on_cspr_trade \
  --token_amount 10000000000 --cspr_amount 100000000000   # amounts in base units / motes
```

The scenario approves the router, then calls `add_liquidity_cspr`; the first deposit creates the
pool and sets the price. Re-run it any time to top up. The deployer holds the LP tokens.

## Publishing

Repo `kubaplas/qwencoin` is public; the site is served from the `gh-pages` branch by
`publish-pages.sh`:

```bash
~/.config/opencode/skills/odra/publish-web/scripts/publish-pages.sh testnet <app id>
```

The CSPR.click application (id above) must have `kubaplas.github.io` registered as its domain;
the mainnet page needs a second application (or the first switched to mainnet). Re-run the
script after every page change or contract re-deploy.

## Known issue at handover

The Odra speculative RPC proxies (`testnet-speculative-rpc.odra.dev`,
`mainnet-speculative-rpc.odra.dev`) answered **404** on 2026-12-05 while the regular RPC proxies
worked — an Odra infrastructure outage, not a project bug. The generated client simulates every
state getter (`getPrice`, `totalSupply`, `isPaused`, `getOwner`, `balanceOf`, …) with
`speculative_exec` on that proxy, so until it recovers:

- the page shows `…` for price, supply, paused, owner and your QWEN balance, but **does** show the
  collected CSPR (read through the regular RPC) and **does** accept buys and admin actions
  (wallet transactions, no proxy involved);
- `check-reads.mjs` fails with the same 404.

Re-run `check-reads.mjs` and `check-page.mjs` once the proxy answers 200 again; the page needs no
change — the getters fill in by themselves.

**Address-string skew (odra-core 2.11.0):** `Address.value` returns the casper-client form
`entity-account-…` / `entity-contract-…`, but `new Address(string)` parses with casper-types 6.1
and only accepts `account-hash-…` / `hash-…` — so feeding `.value` back into the constructor throws
`VmError(Deserialization)`. `web/src/main.ts` normalizes the two forms in `toAddress()` before any
construction; keep doing that for every string that came from a `.value` (connected accounts,
explorer links, event payloads).

**CSPR.click as a read fallback:** its SDK can proxy CSPR.cloud's authenticated RPC to the
frontend (`getCsprCloudProxy()` → `RpcURL` + `RpcDigestToken`, enable the proxy per method in
console.cspr.build). The generated Odra client cannot send that auth header (its JSON-RPC call
sets none), so using it for reads means a hand-rolled fetch layer; the contract-state key encodings
(price/owner live under an opaque `state` dictionary) make that layer fragile. Kept as the option
if Odra's proxies stay down; until then reads ride the regular proxy where possible and the
speculative proxy where not.

## Mainnet

`go-mainnet` skill: readiness review, cost estimate, deployment with real CSPR, the mainnet page
(`publish-pages.sh mainnet <mainnet app id>`) and a CSPR.trade pool. The contract is upgradable,
so the same code goes to mainnet; only the price/supply env vars and the app id change.

## CLI reference

```bash
ODRA_CASPER_LIVENET_ENV=testnet cargo run --bin qwencoin_cli -- <command>
# deploy                                (idempotent install/upgrade)
# scenario status                       (owner, price, supply, balance, paused)
# scenario list_on_cspr_trade ...       (pool)
# contract QwenCoin <entry> [args]      (buy, set_price, pause, unpause, withdraw, ...)
# storage QwenCoin                      (storage layout)
```

`--attached_value 25cspr` pays CSPR; U256/U512 args take raw base units/motes; `--gas` takes a
`cspr` suffix. Transfer CSPR between accounts with
`~/.config/opencode/skills/odra/deploy-to-livenet/scripts/deploy.sh testnet transfer --to <hash> --amount "5 cspr"`.