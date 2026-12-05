//! Steps of `qwencoin.feature`: buying, the price, pausing, withdrawals, ownership.
use crate::common::{params::Tokens, world::TestWorld};
use cucumber::{given, then, when};
use odra::casper_types::U256;
use odra::host::HostRef; // with_tokens
use odra::prelude::Addressable; // address()
use odra::uints::ToU256;
use odra_bdd::types::{account::Account, cspr::CSPRAmount};

#[given(expr = "a qwencoin token at {cspr_amount} CSPR per token")]
fn deploy(world: &mut TestWorld, price: CSPRAmount) {
    world.deploy_qwencoin(price, U256::zero());
}

#[when(expr = "{account} buys qwencoin with {cspr_amount} CSPR")]
fn buy(world: &mut TestWorld, account: Account, amount: CSPRAmount) {
    world.bdd.set_caller(&account);
    world.qwencoin().with_tokens(amount.amount()).buy();
}

#[when(expr = "{account} tries to buy qwencoin with {cspr_amount} CSPR")]
fn try_buy(world: &mut TestWorld, account: Account, amount: CSPRAmount) {
    world.bdd.set_caller(&account);
    let result = world.qwencoin().with_tokens(amount.amount()).try_buy();
    world.record(result);
}

#[then(expr = "{account} has {tokens} QWEN")]
fn has_tokens(world: &mut TestWorld, account: Account, tokens: Tokens) {
    let address = world.bdd.get_address(&account);
    let balance = world.qwencoin().balance_of(&address);
    assert_eq!(
        balance,
        tokens.amount(),
        "{account} holds {balance} base units, expected {}",
        tokens.amount()
    );
}

#[then(expr = "total supply is {tokens} QWEN")]
fn total_supply(world: &mut TestWorld, tokens: Tokens) {
    let supply = world.qwencoin().total_supply();
    assert_eq!(
        supply,
        tokens.amount(),
        "total supply {supply}, expected {}",
        tokens.amount()
    );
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

#[when(expr = "{account} pauses buying")]
fn pause(world: &mut TestWorld, account: Account) {
    world.bdd.set_caller(&account);
    world.qwencoin().pause();
}

#[when(expr = "{account} unpauses buying")]
fn unpause(world: &mut TestWorld, account: Account) {
    world.bdd.set_caller(&account);
    world.qwencoin().unpause();
}

#[when(expr = "{account} sets the price to {cspr_amount} CSPR per token")]
fn set_price(world: &mut TestWorld, account: Account, price: CSPRAmount) {
    world.bdd.set_caller(&account);
    let price_motes = price.amount().to_u256().expect("price fits in U256");
    world.qwencoin().set_price(price_motes);
}

#[when(expr = "{account} tries to set the price to {cspr_amount} CSPR per token")]
fn try_set_price(world: &mut TestWorld, account: Account, price: CSPRAmount) {
    world.bdd.set_caller(&account);
    let price_motes = price.amount().to_u256().expect("price fits in U256");
    let result = world.qwencoin().try_set_price(price_motes);
    world.record(result);
}

#[when(expr = "{account} withdraws {cspr_amount} CSPR to {account}")]
fn withdraw(world: &mut TestWorld, account: Account, amount: CSPRAmount, to: Account) {
    world.bdd.set_caller(&account);
    let to_address = world.bdd.get_address(&to);
    world.qwencoin().withdraw(&to_address, &amount.amount());
}

#[when(expr = "{account} tries to withdraw {cspr_amount} CSPR to {account}")]
fn try_withdraw(world: &mut TestWorld, account: Account, amount: CSPRAmount, to: Account) {
    world.bdd.set_caller(&account);
    let to_address = world.bdd.get_address(&to);
    let result = world.qwencoin().try_withdraw(&to_address, &amount.amount());
    world.record(result);
}

#[when(expr = "{account} transfers ownership to {account}")]
fn transfer_ownership(world: &mut TestWorld, account: Account, to: Account) {
    world.bdd.set_caller(&account);
    let to_address = world.bdd.get_address(&to);
    world.qwencoin().transfer_ownership(&to_address);
}