//! The world of a scenario: a fresh blockchain and the contracts under test. Every scenario
//! starts with a new one, so scenarios never see each other's state.
use odra::casper_types::U256;
use odra::host::{Deployer, HostEnv};
use odra::prelude::*;
use odra_bdd::bdd_env::BDDEnv;
use odra_bdd::types::account::Account;
use qwencoin::qwencoin::{Error, Qwencoin, QwencoinHostRef, QwencoinInitArgs};
use std::fmt::{Debug, Formatter};

/// Raw QWC per whole QWC at 12 decimals.
const UNIT: U256 = u256(1_000_000_000_000);

#[derive(cucumber::World)]
#[world(init = Self::new)]
pub struct TestWorld {
    /// The test environment: accounts by name, the caller, CSPR balances.
    pub bdd: BDDEnv,
    /// How the last `tries to ...` step ended, for `Then it fails with ...`.
    pub last_result: Option<OdraResult<()>>,
    /// The Qwencoin contract, deployed by a `Given` step.
    qwencoin: Option<QwencoinHostRef>,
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

    /// Deploys Qwencoin priced at `tokens_per_cspr` raw QWC per 1 CSPR, with
    /// 1,000,000 QWC minted to the Owner (the deployer, the admin).
    pub fn deploy_qwencoin(&mut self, tokens_per_cspr: U256) {
        self.bdd.set_caller(&Account::OWNER);
        self.qwencoin = Some(Qwencoin::deploy(
            self.bdd.env(),
            QwencoinInitArgs {
                name: "Qwencoin".to_string(),
                symbol: "QWC".to_string(),
                decimals: 12,
                initial_supply: U256::from(1_000_000u64) * UNIT,
                tokens_per_cspr,
            },
        ));
    }

    pub fn qwencoin(&mut self) -> &mut QwencoinHostRef {
        self.qwencoin
            .as_mut()
            .expect("no qwencoin: the scenario needs `Given a Qwencoin contract priced at ...`")
    }

    /// Keeps the outcome of a call that is allowed to fail (`contract.try_bid()`).
    pub fn record<T>(&mut self, result: OdraResult<T>) {
        self.last_result = Some(result.map(|_| ()));
    }

    /// The error a feature file names in `Then it fails with <Name>`.
    pub fn error(name: &str) -> OdraError {
        match name {
            "ZeroPayment" => Error::ZeroPayment.into(),
            "ZeroAmount" => Error::ZeroAmount.into(),
            "NotInitialized" => Error::NotInitialized.into(),
            "AmountOverflow" => Error::AmountOverflow.into(),
            "CallerNotTheOwner" => odra_modules::access::errors::Error::CallerNotTheOwner.into(),
            other => panic!("unknown error name in a feature file: {other}"),
        }
    }
}

impl Debug for TestWorld {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "TestWorld")
    }
}