//! The steps of `qwencoin.feature`: deploying the token, minting it for CSPR,
//! its price, and the money that moves.
use crate::common::{params::QWC, world::TestWorld};
use cucumber::{given, then, when};
use odra::host::HostRef;
use odra::prelude::Addressable;
use odra_bdd::types::{account::Account, cspr::CSPRAmount};

#[given(expr = "a Qwencoin contract priced at {qwc} QWC per CSPR")]
fn deploy_qwencoin(world: &mut TestWorld, rate: QWC) {
    world.deploy_qwencoin(rate.amount());
}

#[when(expr = "{account} mints for {cspr_amount} CSPR")]
fn mint(world: &mut TestWorld, account: Account, cspr: CSPRAmount) {
    world.bdd.set_caller(&account);
    world.qwencoin().with_tokens(cspr.amount()).mint();
}

#[when(expr = "{account} tries to mint for {cspr_amount} CSPR")]
fn try_mint(world: &mut TestWorld, account: Account, cspr: CSPRAmount) {
    world.bdd.set_caller(&account);
    let result = world.qwencoin().with_tokens(cspr.amount()).try_mint();
    world.record(result);
}

/// For payments stated in motes (`1 Motes`), where the unit is already in the sentence.
#[when(expr = "{account} tries to mint for {cspr_amount}")]
fn try_mint_motes(world: &mut TestWorld, account: Account, cspr: CSPRAmount) {
    world.bdd.set_caller(&account);
    let result = world.qwencoin().with_tokens(cspr.amount()).try_mint();
    world.record(result);
}

#[when(expr = "{account} sets the price to {qwc} QWC per CSPR")]
fn set_price(world: &mut TestWorld, account: Account, rate: QWC) {
    world.bdd.set_caller(&account);
    world.qwencoin().set_tokens_per_cspr(rate.amount());
}

#[when(expr = "{account} tries to set the price to {qwc} QWC per CSPR")]
fn try_set_price(world: &mut TestWorld, account: Account, rate: QWC) {
    world.bdd.set_caller(&account);
    let result = world.qwencoin().try_set_tokens_per_cspr(rate.amount());
    world.record(result);
}

#[then(expr = "{account} has {qwc} QWC")]
fn has_qwc(world: &mut TestWorld, account: Account, amount: QWC) {
    let address = world.bdd.get_address(&account);
    let balance = world.qwencoin().balance_of(&address);
    assert_eq!(
        balance,
        amount.amount(),
        "{account} has {balance} raw QWC, expected {}",
        amount.amount()
    );
}

#[then(expr = "the total supply is {qwc} QWC")]
fn total_supply(world: &mut TestWorld, amount: QWC) {
    assert_eq!(world.qwencoin().total_supply(), amount.amount());
}

#[then(expr = "the price is {qwc} QWC per CSPR")]
fn price_is(world: &mut TestWorld, amount: QWC) {
    assert_eq!(world.qwencoin().tokens_per_cspr(), amount.amount());
}

#[then(expr = "the contract holds {cspr_amount} CSPR")]
fn contract_holds(world: &mut TestWorld, amount: CSPRAmount) {
    let address = world.qwencoin().address();
    let balance = world.env().balance_of(&address);
    assert_eq!(
        balance,
        amount.amount(),
        "the contract holds {balance} motes, expected {}",
        amount.amount()
    );
}