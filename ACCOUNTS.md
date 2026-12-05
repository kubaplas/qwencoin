# Accounts (Casper testnet)

Public keys only — safe to commit and share. The secret keys live in `keys/` (git-ignored);
whoever holds a secret key controls the account, and it cannot be recovered or reset.

## Deployer (admin of QwenCoin)

| | |
| --- | --- |
| Public key | `01604ff299fcf7cc7979c1e6dcdf0799b87da8744a31419a18861aee9e301f9195` |
| Account hash | `account-hash-751eb8f4cefe01d0e114f1c12381b8af123b3a24293c799ffe7b8f87d10ca2f0` |
| Secret key | `keys/testnet_secret_key.pem` (mode 600) |
| Explorer | <https://testnet.cspr.live/account/01604ff299fcf7cc7979c1e6dcdf0799b87da8744a31419a18861aee9e301f9195> |
| Faucet | <https://testnet.cspr.live/tools/faucet> — 5,000 test CSPR, once per account |

The deployer is the contract **owner**: it sets the price, pauses buying and withdraws the
collected CSPR. Fund it with the faucet before deploying.

## Reader (web app reads)

| | |
| --- | --- |
| Public key | `01e557a66149e39c145936c09e894f165d196d1e0b788a0ea424200c63149e6ee8` |
| Account hash | `account-hash-9e24b678c1f4a488e0a24485ad4a57a888fe39e31b153bd53242ce763331b84b` |
| Secret key | `keys/reader_secret_key.pem` — **public**: it ships inside the web client's `.wasm` |

Throwaway key for the web app's simulated reads (a read has a sender; the node refuses to
simulate for an account that never existed). Fund it once with 2.5 CSPR from the deployer:

```bash
READER=$(~/.config/opencode/skills/odra/setup-account/scripts/account-hash.sh keys/reader_secret_key.pem)
cargo run --bin qwencoin_cli -- transfer --to "$READER" --amount "2.5 cspr"
```