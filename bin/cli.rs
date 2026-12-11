//! Deploys and interacts with the Qwencoin contract on a livenet.
//!
//! Deploy: `cargo run --bin qwencoin_cli -- deploy`
//! Mint:   `cargo run --bin qwencoin_cli -- scenario mint --cspr 2cspr`
//! Info:   `cargo run --bin qwencoin_cli -- scenario info`

use qwencoin::qwencoin::{Qwencoin, QwencoinInitArgs};
use odra::casper_types::{U256, U512};
use odra::host::{HostEnv, HostRef, InstallConfig};
use odra::prelude::Address;
use odra::schema::casper_contract_schema::NamedCLType;
use odra_cli::{
    cspr,
    deploy::DeployScript,
    scenario::{Args, Error, Scenario, ScenarioMetadata},
    CommandArg, ContractProvider, DeployedContractsContainer, DeployerExt, OdraCli,
};

/// QWC decimals: 1 QWC = 10^12 raw units.
const DECIMALS: u8 = 12;

/// Reads a number from the environment, falling back to the production default.
fn env_or<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Raw QWC per whole QWC (10^DECIMALS).
fn unit() -> U256 {
    let mut factor = U256::from(1u64);
    for _ in 0..DECIMALS {
        factor *= U256::from(10u64);
    }
    factor
}

/// Deploys Qwencoin upgradable, or loads it from `resources/<chain>-contracts.toml`.
pub struct QwencoinDeployScript;

impl DeployScript for QwencoinDeployScript {
    fn deploy(
        &self,
        env: &HostEnv,
        container: &mut DeployedContractsContainer,
    ) -> Result<(), odra_cli::deploy::Error> {
        let initial_supply = env_or("QWC_INITIAL_SUPPLY", 1_000_000u64);
        let qwc_per_cspr = env_or("QWC_PER_CSPR", 10_000u64);
        let unit = unit();
        odra_cli::log(format!(
            "Deploying Qwencoin: {initial_supply} QWC initial supply to the admin, {qwc_per_cspr} QWC per 1 CSPR"
        ));
        let _contract = Qwencoin::load_or_deploy_with_cfg(
            env,
            None,
            QwencoinInitArgs {
                name: "Qwencoin".to_string(),
                symbol: "QWC".to_string(),
                decimals: DECIMALS,
                initial_supply: U256::from(initial_supply) * unit,
                tokens_per_cspr: U256::from(qwc_per_cspr) * unit,
            },
            InstallConfig::upgradable::<Qwencoin>(),
            container,
            cspr!(400), // measured 333.17 CSPR on the Casper VM + margin
        )?;
        Ok(())
    }
}

/// Mints QWC for the caller: pay CSPR, receive QWC at the contract's price.
pub struct MintScenario;

impl Scenario for MintScenario {
    fn args(&self) -> Vec<CommandArg> {
        vec![CommandArg::new(
            "cspr",
            "CSPR to spend for the mint, e.g. `2cspr` or a number of motes",
            NamedCLType::U512,
        )
        .required()]
    }

    fn run(
        &self,
        env: &HostEnv,
        container: &DeployedContractsContainer,
        args: Args,
    ) -> Result<(), Error> {
        let contract = container.contract_ref::<Qwencoin>(env)?;
        let amount = args.get_single::<U512>("cspr")?;
        env.set_gas(cspr!(12)); // measured 9.03 CSPR on the Casper VM + margin
        contract.with_tokens(amount).mint();
        let balance = contract.balance_of(&env.get_account(0));
        odra_cli::log(format!("Minted: QWC balance is now {balance} raw units"));
        Ok(())
    }
}

impl ScenarioMetadata for MintScenario {
    const NAME: &'static str = "mint";
    const DESCRIPTION: &'static str =
        "Mints QWC for the caller by paying CSPR at the contract's price";
}

/// Prints the token's identity, admin, minting price and total supply.
pub struct InfoScenario;

impl Scenario for InfoScenario {
    fn args(&self) -> Vec<CommandArg> {
        vec![]
    }

    fn run(
        &self,
        env: &HostEnv,
        container: &DeployedContractsContainer,
        _args: Args,
    ) -> Result<(), Error> {
        let contract = container.contract_ref::<Qwencoin>(env)?;
        let name = contract.name();
        let symbol = contract.symbol();
        let admin = contract.admin();
        let price = contract.tokens_per_cspr();
        let supply = contract.total_supply();
        odra_cli::log(format!("{name} ({symbol})"));
        odra_cli::log(format!("Admin: {admin:?}"));
        odra_cli::log(format!("Price: {price} raw QWC per 1 CSPR"));
        odra_cli::log(format!("Total supply: {supply} raw QWC"));
        Ok(())
    }
}

impl ScenarioMetadata for InfoScenario {
    const NAME: &'static str = "info";
    const DESCRIPTION: &'static str =
        "Shows the token name, admin, minting price and total supply";
}

/// Opens (or tops up) the QWC/CSPR pool on CSPR.trade, which makes the token tradable.
pub struct ListOnCsprTrade;

impl ListOnCsprTrade {
    /// The CSPR.trade router of the network the CLI is connected to.
    fn router() -> Result<Address, Error> {
        let chain = std::env::var("ODRA_CASPER_LIVENET_CHAIN_NAME").unwrap_or_default();
        let hash = match chain.as_str() {
            "casper-test" => "hash-04a11a367e708c52557930c4e9c1301f4465100d1b1b6d0a62b48d3e32402867",
            "casper" => "hash-1dbac65585475fec53e5b1f9110923c8d232921702097e83105b36751d682186",
            _ => return Err(Error::OdraError { message: format!("CSPR.trade is not deployed on '{chain}'") }),
        };
        Ok(hash.parse::<Address>().expect("a valid package hash"))
    }
}

impl Scenario for ListOnCsprTrade {
    fn args(&self) -> Vec<CommandArg> {
        vec![
            CommandArg::new("token_amount", "Tokens to put in the pool, in the smallest unit", NamedCLType::U256).required(),
            CommandArg::new("cspr_amount", "CSPR to put in the pool, in motes", NamedCLType::U512).required(),
            CommandArg::new("gas", "Payment limit of the add-liquidity transaction, in motes", NamedCLType::U64),
        ]
    }

    fn run(
        &self,
        env: &HostEnv,
        container: &DeployedContractsContainer,
        args: Args,
    ) -> Result<(), Error> {
        use odra::host::HostRef;
        use odra::prelude::Addressable;
        use qwencoin::cspr_trade::CsprTradeRouterHostRef;

        let token_amount = args.get_single::<U256>("token_amount")?;
        let cspr_amount = args.get_single::<U512>("cspr_amount")?;
        let gas = args.get_single::<u64>("gas").unwrap_or(odra_cli::cspr!(500));

        let mut token = container.contract_ref::<Qwencoin>(env)?;
        let token_address = token.address();
        let router = CsprTradeRouterHostRef::new(Self::router()?, env.clone());
        let me = env.caller();

        // 1. Let the router take the tokens.
        env.set_gas(odra_cli::cspr!(5));
        token.approve(&router.address(), &token_amount);

        // 2. Deposit tokens and CSPR. The first deposit creates the pool and sets the price.
        let deadline = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_millis() as u64
            + 20 * 60 * 1000;
        let cspr_as_u256 = U256::from(cspr_amount.as_u128());
        env.set_gas(gas);
        let (tokens_in, cspr_in, lp_tokens) = router.with_tokens(cspr_amount).add_liquidity_cspr(
            token_address,
            token_amount,
            token_amount * 99 / 100,
            cspr_as_u256 * 99 / 100,
            me,
            deadline,
        );
        odra_cli::log(format!("Deposited {tokens_in} token units and {cspr_in} motes; received {lp_tokens} LP tokens."));

        let on_testnet = std::env::var("ODRA_CASPER_LIVENET_CHAIN_NAME").as_deref() == Ok("casper-test");
        let trade = if on_testnet { "https://testnet.cspr.trade" } else { "https://cspr.trade" };
        odra_cli::log(format!("The pool is listed on {trade} (Pool page) a minute or two after the transaction."));
        Ok(())
    }
}

impl ScenarioMetadata for ListOnCsprTrade {
    const NAME: &'static str = "list_on_cspr_trade";
    const DESCRIPTION: &'static str =
        "Adds QWC/CSPR liquidity on CSPR.trade, creating the pool on the first run.";
}

/// Main function to run the CLI tool.
pub fn main() {
    OdraCli::new()
        .about("CLI tool for the Qwencoin contract")
        .deploy(QwencoinDeployScript)
        .contract::<Qwencoin>()
        .scenario(MintScenario)
        .scenario(InfoScenario)
        .scenario(ListOnCsprTrade)
        .build()
        .run();
}