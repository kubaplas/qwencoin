//! Deploys and talks to the `QwenCoin` contract on a live network (NCTL, testnet, mainnet).

use qwencoin::token::{QwenCoin, QwenCoinInitArgs};
use odra::casper_types::U256;
use odra::host::{HostEnv, InstallConfig};
use odra::prelude::Address;
use odra::schema::casper_contract_schema::NamedCLType;
use odra_cli::{
    cspr,
    deploy::DeployScript,
    scenario::{Args, Error, Scenario, ScenarioMetadata},
    CommandArg, ContractProvider, DeployedContractsContainer, DeployerExt, OdraCli,
};

/// Reads a constructor argument from the environment, falling back to the production default.
fn env_or<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Deploys `QwenCoin` once (idempotently) and adds it to the container.
///
/// Constructor arguments come from the environment so a testnet deployment can differ from
/// production without a code change:
/// - `QWENCOIN_PRICE_MOTES` — price of one whole token in motes (default: 10 CSPR)
/// - `QWENCOIN_INITIAL_SUPPLY` — tokens minted to the deployer at init (default: 0, every
///   token comes from a buy)
pub struct QwenCoinDeployScript;

impl DeployScript for QwenCoinDeployScript {
    fn deploy(
        &self,
        env: &HostEnv,
        container: &mut DeployedContractsContainer,
    ) -> Result<(), odra_cli::deploy::Error> {
        let price_motes = env_or("QWENCOIN_PRICE_MOTES", 10_000_000_000u64);
        let initial_supply = env_or("QWENCOIN_INITIAL_SUPPLY", 0u64);
        odra_cli::log(format!(
            "Deploying QwenCoin: price {price_motes} motes/token, initial supply {initial_supply}"
        ));
        let _token = QwenCoin::load_or_deploy_with_cfg(
            env,
            None,
            QwenCoinInitArgs {
                name: "QwenCoin".to_string(),
                symbol: "QWEN".to_string(),
                decimals: 9,
                initial_supply: U256::from(initial_supply),
                price: U256::from(price_motes),
            },
            InstallConfig::upgradable::<QwenCoin>(),
            container,
            // Gas budget: the CasperVM `gas_costs` test measures the install at 337.44 CSPR;
            // this is that plus ~20% (re-measure after changing the contract).
            cspr!(410),
        )?;

        Ok(())
    }
}

/// Prints the state the web app shows: owner, price, supply, collected CSPR, paused flag.
pub struct QwenCoinStatusScenario;

impl Scenario for QwenCoinStatusScenario {
    fn args(&self) -> Vec<CommandArg> {
        vec![]
    }

    fn run(
        &self,
        env: &HostEnv,
        container: &DeployedContractsContainer,
        _args: Args,
    ) -> Result<(), Error> {
        let token = container.contract_ref::<QwenCoin>(env)?;
        odra_cli::log(format!(
            "QwenCoin: owner {}, price {} motes/token, supply {} base units, contract balance {} motes, paused {}",
            token.get_owner().to_string(),
            token.get_price(),
            token.total_supply(),
            token.contract_balance(),
            token.is_paused(),
        ));
        Ok(())
    }
}

impl ScenarioMetadata for QwenCoinStatusScenario {
    const NAME: &'static str = "status";
    const DESCRIPTION: &'static str =
        "Print the QwenCoin owner, price, supply, collected CSPR and paused flag";
}

/// Opens (or tops up) the QWEN/CSPR pool on CSPR.trade, which makes the token tradable.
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
        use odra::casper_types::{U256, U512};
        use odra::host::HostRef;
        use odra::prelude::Addressable;
        use qwencoin::cspr_trade::CsprTradeRouterHostRef;

        let token_amount = args.get_single::<U256>("token_amount")?;
        let cspr_amount = args.get_single::<U512>("cspr_amount")?;
        let gas = args.get_single::<u64>("gas").unwrap_or(odra_cli::cspr!(500));

        let mut token = container.contract_ref::<QwenCoin>(env)?;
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
        "Adds QWEN/CSPR liquidity on CSPR.trade, creating the pool on the first run.";
}

/// Main function to run the CLI tool.
pub fn main() {
    OdraCli::new()
        .about("CLI tool for qwencoin smart contract")
        .deploy(QwenCoinDeployScript)
        .contract::<QwenCoin>()
        .scenario(QwenCoinStatusScenario)
        .scenario(ListOnCsprTrade)
        .build()
        .run();
}