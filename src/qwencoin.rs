use odra::casper_types::{U256, U512};
use odra::prelude::*;
use odra::uints::{ToU256, ToU512};
use odra_modules::access::Ownable;
use odra_modules::cep18_token::Cep18;

/// 1 CSPR is 10^9 motes.
const MOTES_PER_CSPR: U512 = u512(1_000_000_000);

/// Errors of the Qwencoin contract.
#[odra::odra_error]
pub enum Error {
    /// The minting price was never set.
    NotInitialized = 1,
    /// A mint was attempted without any CSPR attached.
    ZeroPayment = 2,
    /// The payment was too small to mint even one raw QWC.
    ZeroAmount = 3,
    /// The minting amount did not fit the arithmetic (overflow).
    AmountOverflow = 4,
}

/// Emitted when someone mints QWC by paying CSPR.
#[odra::event]
pub struct TokensMinted {
    /// The account that paid and received the QWC.
    pub minter: Address,
    /// Raw QWC minted to the minter.
    pub amount: U256,
    /// CSPR paid, in motes, forwarded to the admin.
    pub paid: U512,
}

/// Emitted when the admin changes the minting price.
#[odra::event]
pub struct PriceChanged {
    /// The price before the change: raw QWC per 1 CSPR.
    pub old_rate: U256,
    /// The price after the change: raw QWC per 1 CSPR.
    pub new_rate: U256,
}

/// Qwencoin (QWC): a CEP-18 fungible token whose minting is paid in CSPR.
///
/// The deployer is the admin: the initial supply is minted to it at deploy,
/// and every later mint forwards its CSPR payment to it. Anyone can mint by
/// paying CSPR to [`mint`]: the contract mints `tokens_per_cspr` raw QWC per
/// 1 CSPR paid, to the payer.
#[odra::module(
    events = [TokensMinted, PriceChanged],
    errors = Error,
    name = "Qwencoin",
    version = "1.0.0"
)]
pub struct Qwencoin {
    /// The admin: the deployer, who receives the CSPR paid for minting.
    ownable: SubModule<Ownable>,
    /// The QWC token itself (CEP-18 standard).
    token: SubModule<Cep18>,
    /// The minting price: raw QWC (10^-decimals units) minted per 1 CSPR.
    tokens_per_cspr: Var<U256>,
}

/// Module implementation.
#[odra::module]
impl Qwencoin {
    /// Sets up the token and the minting price.
    ///
    /// The initial supply is minted to the deployer, who becomes the admin
    /// (the owner of the contract). `tokens_per_cspr` is the price: how many
    /// raw QWC units are minted per 1 CSPR (10^9 motes) paid.
    pub fn init(
        &mut self,
        name: String,
        symbol: String,
        decimals: u8,
        initial_supply: U256,
        tokens_per_cspr: U256,
    ) {
        let admin = self.env().caller();
        self.ownable.init(admin);
        self.token.init(symbol, name, decimals, initial_supply);
        self.tokens_per_cspr.set(tokens_per_cspr);
    }

    /// Mints QWC for the caller: pay CSPR, receive `tokens_per_cspr` raw QWC
    /// per 1 CSPR paid. The payment is forwarded to the admin in the same
    /// transaction, so the contract never holds a balance.
    #[odra(payable)]
    pub fn mint(&mut self) {
        let caller = self.env().caller();
        let paid = self.env().attached_value();
        if paid.is_zero() {
            self.env().revert(Error::ZeroPayment);
        }
        let rate = self.tokens_per_cspr.get_or_revert_with(Error::NotInitialized);
        // Raw QWC to mint: paid motes * raw QWC per CSPR / motes per CSPR.
        let product = match paid.checked_mul(rate.to_u512()) {
            Some(product) => product,
            None => self.env().revert(Error::AmountOverflow),
        };
        // MOTES_PER_CSPR is a nonzero constant, so this division cannot fail.
        let raw_amount = product / MOTES_PER_CSPR;
        let amount = match raw_amount.to_u256() {
            Ok(amount) => amount,
            Err(_) => self.env().revert(Error::AmountOverflow),
        };
        if amount.is_zero() {
            self.env().revert(Error::ZeroAmount);
        }
        let admin = self.ownable.get_owner();
        self.env().transfer_tokens(&admin, &paid);
        self.token.raw_mint(&caller, &amount);
        self.env().emit_event(TokensMinted {
            minter: caller,
            amount,
            paid,
        });
    }

    /// Sets the minting price: raw QWC minted per 1 CSPR paid. Only the admin.
    pub fn set_tokens_per_cspr(&mut self, new_rate: U256) {
        let caller = self.env().caller();
        self.ownable.assert_owner(&caller);
        let old_rate = self.tokens_per_cspr.get_or_revert_with(Error::NotInitialized);
        self.tokens_per_cspr.set(new_rate);
        self.env().emit_event(PriceChanged {
            old_rate,
            new_rate,
        });
    }

    /// The admin account: the deployer, which receives the CSPR paid for minting.
    pub fn admin(&self) -> Address {
        self.ownable.get_owner()
    }

    /// The current minting price: raw QWC minted per 1 CSPR paid.
    pub fn tokens_per_cspr(&self) -> U256 {
        self.tokens_per_cspr.get_or_default()
    }

    // Delegate the standard CEP-18 interface to the token submodule.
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use odra::host::{Deployer, HostRef};

    /// Raw QWC per whole QWC at 12 decimals.
    const UNIT: U256 = u256(1_000_000_000_000);

    fn setup() -> (odra::host::HostEnv, QwencoinHostRef) {
        let env = odra_test::env();
        let contract = Qwencoin::deploy(
            &env,
            QwencoinInitArgs {
                name: "Qwencoin".to_string(),
                symbol: "QWC".to_string(),
                decimals: 12,
                initial_supply: U256::from(1_000_000u64) * UNIT,
                tokens_per_cspr: U256::from(10_000u64) * UNIT,
            },
        );
        (env, contract)
    }

    /// Measures what the install and each call cost on the Casper VM, for the
    /// deploy script's gas budgets:
    /// `cargo odra build && ODRA_BACKEND=casper cargo test gas_costs -- --nocapture`
    #[test]
    fn gas_costs() {
        let (env, mut contract) = setup();
        // A mint of 2 CSPR by a buyer (account 1).
        env.set_caller(env.get_account(1));
        contract.with_tokens(U512::from(2_000_000_000u64)).mint();
        // A price change by the admin (account 0).
        env.set_caller(env.get_account(0));
        contract.set_tokens_per_cspr(U256::from(20_000u64) * UNIT);
        println!("{}", env.gas_report());
    }
}