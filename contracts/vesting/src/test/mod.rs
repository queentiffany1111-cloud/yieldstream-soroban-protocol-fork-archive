mod claim;
mod clawback;
mod create;
mod math;
mod views;

extern crate std;

use crate::{YieldStreamVesting, YieldStreamVestingClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env,
};

pub struct TestFixture<'a> {
    pub contract_id: Address,
    pub client: YieldStreamVestingClient<'a>,
    pub creator: Address,
    pub beneficiary: Address,
    pub token_id: Address,
    pub token: token::Client<'a>,
    pub token_admin: token::StellarAssetClient<'a>,
}

pub fn setup_test<'a>(env: &'a Env) -> TestFixture<'a> {
    env.mock_all_auths();
    env.ledger().set_timestamp(1_000);

    let contract_id = env.register(YieldStreamVesting, ());
    let client = YieldStreamVestingClient::new(env, &contract_id);

    let creator = Address::generate(env);
    let beneficiary = Address::generate(env);

    let token_admin_address = Address::generate(env);
    let token_contract = env.register_stellar_asset_contract_v2(token_admin_address.clone());
    let token_id = token_contract.address();
    let token = token::Client::new(env, &token_id);
    let token_admin = token::StellarAssetClient::new(env, &token_id);

    // Fund the creator with 10,000,000 tokens.
    token_admin.mint(&creator, &10_000_000);

    TestFixture {
        contract_id,
        client,
        creator,
        beneficiary,
        token_id,
        token,
        token_admin,
    }
}

/// Creates a schedule with the canonical test timeline:
/// `start = 1_000`, `cliff = 2_000`, `end = 6_000`.
pub fn create_default_schedule(fixture: &TestFixture<'_>, total_amount: i128) -> u32 {
    fixture.client.create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &total_amount,
        &1_000,
        &2_000,
        &6_000,
    )
}
