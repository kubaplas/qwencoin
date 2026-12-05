//! QwenCoin (QWEN): a CEP-18 token sold against CSPR deposits.
//!
//! Anyone buys tokens by depositing CSPR through the payable `buy` entry point; the deposit is
//! converted at the current price (motes per one whole token, floor division) and minted to the
//! buyer. The collected CSPR stays in the contract until the owner withdraws it. The owner — the
//! deployer — also sets the price and pauses/unpauses buying.
use odra::{casper_types::{U256, U512}, prelude::*};
use odra::uints::{ToU256, ToU512};
use odra_modules::access::Ownable;
use odra_modules::cep18_token::Cep18;
use odra_modules::security::Pauseable;

/// Errors of the buy/price/withdraw rules. Codes 1..19 stay clear of the `odra-modules`
/// ranges (access 20000+, security 21000+, cep18 60001+).
#[odra::odra_error]
pub enum Error {
    /// The deposit was below the price of one whole token.
    InsufficientDeposit = 1,
    /// A zero price was used or set.
    ZeroPrice = 2,
    /// The withdrawal was above the contract's CSPR balance.
    InsufficientContractBalance = 3,
    /// The minted token amount did not fit in a U256.
    TokenAmountOverflow = 4,
    /// The price was never initialised.
    PriceNotSet = 5,
}

/// Emitted when a buyer deposits CSPR and receives tokens.
#[odra::event]
pub struct Bought {
    /// The account that bought.
    pub buyer: Address,
    /// The CSPR deposited, in motes.
    pub cspr_amount: U512,
    /// The tokens minted, in base units (9 decimals).
    pub tokens: U256,
}

/// Emitted when the owner changes the price.
#[odra::event]
pub struct PriceChanged {
    /// The price before the change, in motes per token.
    pub old_price: U256,
    /// The price after the change, in motes per token.
    pub new_price: U256,
}

/// Emitted when the owner withdraws collected CSPR.
#[odra::event]
pub struct CsprWithdrawn {
    /// The account the CSPR was sent to.
    pub to: Address,
    /// The amount withdrawn, in motes.
    pub amount: U512,
}

/// The qwencoin contract: a CEP-18 token sold against CSPR deposits.
#[odra::module(
    events = [Bought, PriceChanged, CsprWithdrawn],
    errors = Error,
    name = "QwenCoin",
    version = "0.1.0"
)]
pub struct QwenCoin {
    /// The CEP-18 token itself.
    token: SubModule<Cep18>,
    /// Owner-only access control (price, pause, withdraw).
    ownable: SubModule<Ownable>,
    /// Emergency stop for buying.
    pauseable: SubModule<Pauseable>,
    /// The price of one whole token, in motes.
    price: Var<U256>,
}

/// Entry points of the contract.
#[odra::module]
impl QwenCoin {
    /// Initializes the token, the owner and the sale price.
    ///
    /// `price` is the cost of one whole token in motes (1 QWEN = 10^9 base units).
    /// `initial_supply` is minted to the deployer; with 0 every token comes from a buy.
    pub fn init(
        &mut self,
        name: String,
        symbol: String,
        decimals: u8,
        initial_supply: U256,
        price: U256,
    ) {
        if price == U256::zero() {
            self.env().revert(Error::ZeroPrice);
        }
        let caller = self.env().caller();
        self.ownable.init(caller);
        self.price.set(price);
        self.token.init(symbol, name, decimals, initial_supply);
    }

    /// Buys tokens by depositing CSPR at the current price.
    ///
    /// Mints `floor(deposit * 10^decimals / price)` tokens to the caller; the remainder of
    /// the deposit (below one base unit) stays in the contract for the owner to withdraw.
    #[odra(payable)]
    pub fn buy(&mut self) {
        self.pauseable.require_not_paused();
        let price = self.price.get_or_revert_with(Error::PriceNotSet);
        let paid: U512 = self.env().attached_value();
        let price_motes = price.to_u512();
        if paid < price_motes {
            self.env().revert(Error::InsufficientDeposit);
        }
        // The price is motes per whole token, while token amounts are in base units
        // (10^decimals per whole token): scale the deposit before dividing.
        let decimals = self.token.decimals();
        let mut unit = U512::from(1u64);
        for _ in 0..decimals {
            unit = match U512::checked_mul(unit, U512::from(10u64)) {
                Some(next) => next,
                None => self.env().revert(Error::TokenAmountOverflow),
            };
        }
        let tokens = match (paid * unit / price_motes).to_u256() {
            Ok(tokens) => tokens,
            Err(_) => self.env().revert(Error::TokenAmountOverflow),
        };
        let buyer = self.env().caller();
        self.token.raw_mint(&buyer, &tokens);
        self.env().emit_event(Bought {
            buyer,
            cspr_amount: paid,
            tokens,
        });
    }

    /// Sets the price of one whole token, in motes. Owner only.
    pub fn set_price(&mut self, new_price: U256) {
        self.ownable.assert_owner(&self.env().caller());
        if new_price == U256::zero() {
            self.env().revert(Error::ZeroPrice);
        }
        let old_price = self.price.get_or_revert_with(Error::PriceNotSet);
        self.price.set(new_price);
        self.env().emit_event(PriceChanged {
            old_price,
            new_price,
        });
    }

    /// Withdraws collected CSPR to `to`. Owner only.
    pub fn withdraw(&mut self, to: &Address, amount: &U512) {
        self.ownable.assert_owner(&self.env().caller());
        let balance = self.env().self_balance();
        if *amount > balance {
            self.env().revert(Error::InsufficientContractBalance);
        }
        self.env().transfer_tokens(to, amount);
        self.env().emit_event(CsprWithdrawn {
            to: *to,
            amount: *amount,
        });
    }

    /// Pauses buying. Owner only.
    pub fn pause(&mut self) {
        self.ownable.assert_owner(&self.env().caller());
        self.pauseable.pause();
    }

    /// Unpauses buying. Owner only.
    pub fn unpause(&mut self) {
        self.ownable.assert_owner(&self.env().caller());
        self.pauseable.unpause();
    }

    /// Returns the price of one whole token, in motes.
    pub fn get_price(&self) -> U256 {
        self.price.get_or_revert_with(Error::PriceNotSet)
    }

    /// Returns the CSPR the contract holds, in motes.
    pub fn contract_balance(&self) -> U512 {
        self.env().self_balance()
    }

    // Delegate the CEP-18 interface and ownership to the submodules.
    // `renounce_ownership` is deliberately not delegated: the contract pays its owner,
    // and without an owner the withdrawal would revert and the funds would be stuck.
    delegate! {
        to self.token {
            /// Returns the name of the token.
            fn name(&self) -> String;

            /// Returns the symbol of the token.
            fn symbol(&self) -> String;

            /// Returns the number of decimals the token uses.
            fn decimals(&self) -> u8;

            /// Returns the total supply of the token.
            fn total_supply(&self) -> U256;

            /// Returns the balance of the given address.
            fn balance_of(&self, address: &Address) -> U256;

            /// Returns the amount of tokens the owner has allowed the spender to spend.
            fn allowance(&self, owner: &Address, spender: &Address) -> U256;

            /// Approves the spender to spend the given amount of tokens on behalf of the caller.
            fn approve(&mut self, spender: &Address, amount: &U256);

            /// Decreases the allowance of the spender by the given amount.
            fn decrease_allowance(&mut self, spender: &Address, decr_by: &U256);

            /// Increases the allowance of the spender by the given amount.
            fn increase_allowance(&mut self, spender: &Address, inc_by: &U256);

            /// Transfers tokens from the caller to the recipient.
            fn transfer(&mut self, recipient: &Address, amount: &U256);

            /// Transfers tokens from the owner to the recipient using the spender's allowance.
            fn transfer_from(&mut self, owner: &Address, recipient: &Address, amount: &U256);
        }
        to self.ownable {
            /// Returns the address of the owner.
            fn get_owner(&self) -> Address;

            /// Transfers ownership to `new_owner`. The caller must be the owner.
            fn transfer_ownership(&mut self, new_owner: &Address);
        }
        to self.pauseable {
            /// Returns true while buying is paused.
            fn is_paused(&self) -> bool;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use odra::host::{Deployer, HostRef};

    fn setup() -> (odra::host::HostEnv, QwenCoinHostRef) {
        let env = odra_test::env();
        let token = QwenCoin::deploy(
            &env,
            QwenCoinInitArgs {
                name: "QwenCoin".to_string(),
                symbol: "QWEN".to_string(),
                decimals: 9,
                initial_supply: U256::zero(),
                price: U256::from(10_000_000_000u64), // 10 CSPR per token
            },
        );
        (env, token)
    }

    /// The rules live as scenarios in `tests/features/qwencoin.feature`; this report is the
    /// exception. `cargo odra build && ODRA_BACKEND=casper cargo test gas_costs -- --nocapture`
    /// prints what the install and each call cost on the Casper execution engine — the numbers
    /// the deploy script's gas budget is set from.
    #[test]
    fn gas_costs() {
        let (env, mut token) = setup();
        env.set_caller(env.get_account(1));
        token.with_tokens(U512::from(25_000_000_000u64)).buy();
        env.set_caller(env.get_account(0));
        token.set_price(U256::from(20_000_000_000u64));
        token.pause();
        token.unpause();
        token.withdraw(&env.get_account(1), &U512::from(10_000_000_000u64));
        println!("{}", env.gas_report());
    }

    #[test]
    fn buy_mints_floor_of_deposit_over_price() {
        let (env, token) = setup();
        env.set_caller(env.get_account(1));
        // 25 CSPR at 10 CSPR/token: 2.5 tokens, the 5 CSPR remainder stays in the contract.
        token.with_tokens(U512::from(25_000_000_000u64)).buy();
        let buyer = env.get_account(1);
        assert_eq!(token.balance_of(&buyer), U256::from(2_500_000_000u64));
        assert_eq!(token.total_supply(), U256::from(2_500_000_000u64));
        assert_eq!(env.balance_of(&token), U512::from(25_000_000_000u64));
    }

    #[test]
    fn deposit_below_one_token_reverts() {
        let (env, token) = setup();
        env.set_caller(env.get_account(1));
        let err = token
            .with_tokens(U512::from(5_000_000_000u64))
            .try_buy()
            .unwrap_err();
        assert_eq!(err, Error::InsufficientDeposit.into());
        assert_eq!(env.balance_of(&token), U512::zero());
    }

    #[test]
    fn only_owner_changes_price_and_withdraws() {
        let (env, mut token) = setup();
        env.set_caller(env.get_account(1));
        token.with_tokens(U512::from(25_000_000_000u64)).buy();

        let err = token.try_set_price(U256::from(1u64)).unwrap_err();
        assert_eq!(err, odra_modules::access::errors::Error::CallerNotTheOwner.into());
        let err = token
            .try_withdraw(&env.get_account(1), &U512::from(10_000_000_000u64))
            .unwrap_err();
        assert_eq!(err, odra_modules::access::errors::Error::CallerNotTheOwner.into());

        env.set_caller(env.get_account(0));
        token.set_price(U256::from(20_000_000_000u64));
        assert_eq!(token.get_price(), U256::from(20_000_000_000u64));
        token.withdraw(&env.get_account(1), &U512::from(10_000_000_000u64));
        assert_eq!(env.balance_of(&token), U512::from(15_000_000_000u64));
    }

    #[test]
    fn paused_buying_is_refused() {
        let (env, mut token) = setup();
        env.set_caller(env.get_account(0)); // the owner pauses
        token.pause();
        env.set_caller(env.get_account(1));
        let err = token
            .with_tokens(U512::from(25_000_000_000u64))
            .try_buy()
            .unwrap_err();
        assert_eq!(err, odra_modules::security::errors::Error::UnpausedRequired.into());
        env.set_caller(env.get_account(0));
        token.unpause();
        env.set_caller(env.get_account(1));
        token.with_tokens(U512::from(25_000_000_000u64)).buy();
        assert_eq!(token.balance_of(&env.get_account(1)), U256::from(2_500_000_000u64));
    }
}