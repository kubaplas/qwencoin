# Qwencoin — guide

Qwencoin (QWC) is a CEP-18 token on Casper with a public minting page: anyone can buy freshly
minted QWC with CSPR at the contract's price, 10,000 QWC per 1 CSPR. The token exists on **testnet**
now; the page is live; mainnet is a separate decision (section 6).

## 1. What you have

- **Contract `Qwencoin`** (`src/qwencoin.rs`, Odra 2.12.0): a CEP-18 token composed of
  `SubModule<Ownable>` + `SubModule<Cep18>`. Deployed **upgradable**, admin = the deployer.
  Testnet package: `hash-05900d4da41d533ad1d84b5a83bd84bd77a6b8ed545fe9a0ce44b0bd4919e1fe`
  → <https://testnet.cspr.live/contract-package/hash-05900d4da41d533ad1d84b5a83bd84bd77a6b8ed545fe9a0ce44b0bd4919e1fe>
  Deploy transaction: <https://testnet.cspr.live/transaction/4cec916c6123c50316b7c69d2a3edbf2ad5744b40399cb4402f3f4afc751739b>
- **Token parameters**: name `Qwencoin`, symbol `QWC`, 12 decimals, initial supply 1,000,000 QWC
  (10^18 raw units) minted to the admin at deploy; price `tokens_per_cspr` = 10^16 raw QWC per
  1 CSPR (= 10,000 QWC per CSPR).
- **Web app** (`web/`): mint page with the CSPR.click top bar (sign-in, theme, network switch).
  Live at **<https://kubaplas.github.io/qwencoin/testnet/>** (GitHub Pages, branch `gh-pages`).
- **Liquidity**: a QWC/CSPR pool on CSPR.trade testnet, 100,000 QWC : 10 CSPR (same 10,000 QWC per
  CSPR ratio as the mint price), opened from the admin account:
  <https://testnet.cspr.live/transaction/397574936f6d89f945efde81a924f861b43cef2cde9527f12ef83236d723a2bf>
  Pool page on <https://testnet.cspr.trade>.

## 2. How it works

- **Minting**: `mint()` is payable. You send CSPR, get `payment × tokens_per_cspr / 1 CSPR` raw QWC
  (at today's price: 1 CSPR → 10,000 QWC). The minted QWC goes to you; **the CSPR you pay goes
  straight to the admin** in the same transaction — the contract holds no balance.
- **Anyone can mint.** The price is only changeable by the admin (`set_tokens_per_cspr`).
- **Nothing happens by itself**: every state change is a transaction someone approves in a wallet
  (or signs with a key on the CLI). The contract does not print tokens on a schedule.
- Failures report readable errors: `ZeroPayment` (paid 0), `ZeroAmount` (payment too small to mint
  anything at the current price), `AmountOverflow`, `NotInitialized`, and `CallerNotTheOwner`
  (price change by a non-admin). Events: `TokensMinted {minter, amount, paid}`, `PriceChanged`,
  plus the standard CEP-18 `Mint`/`Transfer` and `OwnershipTransferred`.
- **Transfers**: full CEP-18 — `transfer`, `transfer_from`, `approve`, `increase_allowance`,
  `decrease_allowance`, `balance_of`, `total_supply`, `name`, `symbol`, `decimals`, `owner`.

## 3. Try it

Public site (safe to share; visitors pay only test CSPR from the faucet):
**<https://kubaplas.github.io/qwencoin/testnet/>**

Wallet: install **Casper Wallet** (browser extension or mobile) or use Ledger/MetaMask through
CSPR.click; set it to the **Testnet** network. No CSPR yet? The faucet:
<https://faucet.cspr.build> (test CSPR, free).

Locally:

```bash
cd web && npm install && npm run dev    # http://localhost:5173, reads the testnet contracts
```

(`web/.env.local` holds the CSPR.click app id `cd3141ab-fb75-43f0-9fa5-192b2e6e`, registered for
`localhost` and `kubaplas.github.io`, RPC node proxy on.)

Script of actions, and what to expect after each:

1. Open the site signed out: the price line reads **10,000 QWC per 1 CSPR**, supply 1,010,000 QWC
   (the extra 10,000 is the test mint below), admin is your main account.
2. **Sign in** in the top bar with Casper Wallet on Testnet. Your QWC balance appears under the form.
3. Type `2.5` in the CSPR field: the preview shows **25,000 QWC**.
4. Press **Mint**, approve in the wallet: status shows the explorer link; your balance rises by
   25,000 QWC; supply rises with it. The 2.5 CSPR landed in the admin account the same transaction.
5. See it on the explorer: contract page above, or your account on <https://testnet.cspr.live>.
6. Trade QWC on <https://testnet.cspr.trade> against the pool (10 CSPR : 100,000 QWC side).
7. Admin only, from the CLI (section 4): change the price and watch the page's price line update.

## 4. Change it

- **The rules live in plain language** in `tests/features/qwencoin.feature` (7 scenarios: initial
  supply, mint at price, zero payment, too-small payment, price change by admin, price change
  rejected for others, events). Edit there, then make the contract match and the tests pass again.
- **Tests**: `cargo odra test` (fast, in-memory OdraVM) and `cargo odra test -b casper` (real wasm
  on CasperVM). All pass on both.
- **Redeploy / upgrade**: `cargo odra build`, then
  `ODRA_CASPER_LIVENET_ENV=testnet cargo run --bin qwencoin_cli -- deploy` — the same deploy
  scenario upgrades the existing contract in place (it was installed upgradable).
- **CLI actions**: `... -- mint --cspr 2` (mint as the CLI's key), `... -- info` (state),
  `... -- list_on_cspr_trade --token_amount <raw> --cspr_amount <motes>` (pool top-up),
  prefix everything with `ODRA_CASPER_LIVENET_ENV=testnet` and run via
  `/home/kuba/.config/opencode/skills/odra/deploy-to-livenet/scripts/deploy.sh testnet ...`.
- **Regenerate the client** after contract changes:
  `/home/kuba/.config/opencode/skills/odra/web-app/scripts/build-client.sh`, then
  `sync-contracts.sh`, then rebuild `web/`.
- **Publish the page again** after any page or contract change:
  `/home/kuba/.config/opencode/skills/odra/publish-web/scripts/publish-pages.sh testnet cd3141ab-fb75-43f0-9fa5-192b2e6e`
  (the app id is not a secret; it ships in the page).

## 5. Accounts and keys

| File | What | Secret? |
| --- | --- | --- |
| `keys/testnet_secret_key.pem` | deployer/admin key on testnet (copy of `~/Dokumenty/Klucze/kuba-glowny_02036d9b.pem`) | yes — back it up |
| `testnet.env` | node URL, chain name, key path for the CLI | contains the key path, not the key itself |
| `web/.env.local` | CSPR.click app id for local dev | no (ships in the page) |

- Admin account: `account-hash-1ef371ec8f3626883a90a68c400672df0e988c0f76e7fd28beedfdb283a05bd4`
  (public key `02036d9b880e44254afaf34330e57703a63aec53b5918d4470059b67a4a906350105`). It holds the
  initial 1,000,000 QWC, the owner right, and receives every mint payment. Losing this key means
  losing admin rights (a new admin requires an `OwnershipTransferred`, which only the old one can
  sign) — back the key up.
- Everything else (`keys/`, `*.env`) is git-ignored; the public repository carries no secrets.

## 6. Going to mainnet

Checklist (the `go-mainnet` skill walks it; costs measured on testnet, mainnet gas differs):

1. Fund a mainnet key with **real CSPR** (no faucet). Budget per action, measured on testnet:
   install/upgraded deploy ≈ 350 CSPR gas budget consumed 333 (charged 349.9 with the 400 budget
   limit; on mainnet re-measure), a mint ≈ 7.6 CSPR for a 1 CSPR payment (gas only — the payment
   itself reaches the admin), price change ≈ 0.3 CSPR.
2. Deploy with `deploy-to-livenet` on `mainnet` (same upgradable scenario; a new admin account
   becomes owner).
3. Create a **second CSPR.click application** set to mainnet, domain `kubaplas.github.io`, RPC node
   proxy on; publish with `publish-pages.sh mainnet <mainnet app id>`.
4. What changes for users: real CSPR at real value, the faucet is gone, transactions cost real
   fees. The rules do not change — same contract, same page code.
5. Listing on CSPR.trade mainnet costs real CSPR in fees (~410 CSPR at testnet's measured fees;
   re-measure) — ask before opening the pool.

## 7. Words used

- **CEP-18** — Casper's fungible-token standard (the CSPR itself is CEP-18).
- **Motes** — the smallest CSPR unit: 1 CSPR = 10^9 motes.
- **Raw units** — token amounts before the `decimals` division; QWC has 12 decimals, so 1 QWC =
  10^12 raw units.
- **U256 / U512** — Casper's big-integer types; U512 for amounts that may exceed 2^256 (payments
  times prices), U256 for token amounts.
- **Package hash** — the explorer name of a deployed contract (`hash-…`); the CLI also calls it
  `contract-package-…` when signing transactions.
- **Entrypoint** — a contract function callable on-chain (`mint`, `set_tokens_per_cspr`, …).
- **Upgradable** — installed so the same contract instance can be replaced by a new wasm build
  without changing its address.
- **CSPR.click** — the wallet bridge that draws the sign-in bar and asks wallets to sign; its
  **app id** (console.cspr.build) also proxies the page's contract reads.
- **App id** — the public identifier of a CSPR.click application: which network and which domains
  the page may run from. Not a secret.
- **Pool / LP tokens** — on CSPR.trade a pool holds QWC and CSPR side by side so anyone can swap;
  the deposit of a pool's opener earns LP tokens redeeming their share.
- **OdraVM / CasperVM** — Odra's in-memory test backend (fast) and the real chain engine (via wasm).
- **BDD scenario** — a feature file of Given/When/Then sentences (`tests/features/`) that doubles
  as the contract's written rules and as tests.