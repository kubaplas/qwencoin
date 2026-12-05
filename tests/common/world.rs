//! The world of a scenario: a fresh blockchain and the contracts under test. Every scenario
//! starts with a new one, so scenarios never see each other's state.
use odra::casper_types::U256;
use odra::host::{Deployer, HostEnv};
use odra::prelude::*;
use odra::uints::ToU256;
use odra_bdd::bdd_env::BDDEnv;
use odra_bdd::types::{account::Account, cspr::CSPRAmount};
use qwencoin::token::{Error, QwenCoin, QwenCoinHostRef, QwenCoinInitArgs};
use std::fmt::{Debug, Formatter};

#[derive(cucumber::World)]
#[world(init = Self::new)]
pub struct TestWorld {
    /// The test environment: accounts by name, the caller, CSPR balances.
    pub bdd: BDDEnv,
    /// How the last `tries to ...` step ended, for `Then it fails with ...`.
    pub last_result: Option<OdraResult<()>>,
    /// The qwencoin token every scenario buys from.
    qwencoin: Option<QwenCoinHostRef>,
}

impl TestWorld {
    fn new() -> Self {
        Self {
            // `odra_test::env()` is OdraVM, or CasperVM under `cargo odra test -b casper`.
            bdd: BDDEnv::new(odra_test::env()),
            last_result: None,
            qwencoin: None,
        }
    }

    pub fn env(&self) -> &HostEnv {
        self.bdd.env()
    }

    /// Keeps the outcome of a call that is allowed to fail (`contract.try_bid()`).
    pub fn record<T>(&mut self, result: OdraResult<T>) {
        self.last_result = Some(result.map(|_| ()));
    }

    /// Deploys QWEN owned by the `Owner` account, sold at `price` CSPR per token.
    pub fn deploy_qwencoin(&mut self, price: CSPRAmount, initial_supply: U256) {
        self.bdd.set_caller(&Account::OWNER);
        let price_motes = price.amount().to_u256().expect("price fits in U256");
        self.qwencoin = Some(
            QwenCoin::deploy(
                self.bdd.env(),
                QwenCoinInitArgs {
                    name: "QwenCoin".to_string(),
                    symbol: "QWEN".to_string(),
                    decimals: 9,
                    initial_supply,
                    price: price_motes,
                },
            ),
        );
    }

    /// The deployed token; panics when the scenario has no `Given a qwencoin token ...`.
    pub fn qwencoin(&mut self) -> &mut QwenCoinHostRef {
        self.qwencoin
            .as_mut()
            .expect("no qwencoin: the scenario needs `Given a qwencoin token ...`")
    }

    /// The error a feature file names in `Then it fails with <Name>`.
    pub fn error(name: &str) -> OdraError {
        match name {
            "InsufficientDeposit" => Error::InsufficientDeposit.into(),
            "ZeroPrice" => Error::ZeroPrice.into(),
            "InsufficientContractBalance" => Error::InsufficientContractBalance.into(),
            "CallerNotTheOwner" => odra_modules::access::errors::Error::CallerNotTheOwner.into(),
            "UnpausedRequired" => odra_modules::security::errors::Error::UnpausedRequired.into(),
            other => panic!("unknown error name in a feature file: {other}"),
        }
    }
}

impl Debug for TestWorld {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "TestWorld")
    }
}