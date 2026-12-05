# Changelog

Changelog for `qwencoin`.

## [0.1.0] - 2026-12-05
### Added
- `QwenCoin` (QWEN): a CEP-18 token with 9 decimals, sold against CSPR deposits.
- `buy` — anyone deposits CSPR and receives `floor(deposit * 10^9 / price)` tokens.
- Owner-only `set_price`, `pause`, `unpause` and `withdraw` (the collected CSPR).
- Upgradable deployment; price and initial supply configurable at deploy time
  (`QWENCOIN_PRICE_MOTES`, `QWENCOIN_INITIAL_SUPPLY`).
- BDD scenarios for every rule in `tests/features/qwencoin.feature`.