//! Deploys and talks to the `QwenCoin` contract on a live network (NCTL, testnet, mainnet).

use qwencoin::token::{QwenCoin, QwenCoinInitArgs};
use odra::casper_types::U256;
use odra::host::{HostEnv, InstallConfig};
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
            // Gas budget: the `gas_costs` test on CasperVM measures the install; this is
            // that measurement plus ~20% (tune after `ODRA_BACKEND=casper cargo test gas_costs`).
            cspr!(400),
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

/// Main function to run the CLI tool.
pub fn main() {
    OdraCli::new()
        .about("CLI tool for qwencoin smart contract")
        .deploy(QwenCoinDeployScript)
        .contract::<QwenCoin>()
        .scenario(QwenCoinStatusScenario)
        .build()
        .run();
}