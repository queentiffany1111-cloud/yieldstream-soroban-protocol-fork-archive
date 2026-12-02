use super::{create_default_schedule, setup_test};
use crate::errors::ContractError;
use crate::types::VestingStatus;
use soroban_sdk::{testutils::Ledger, Env};

#[test]
fn test_claim_before_cliff_returns_nothing() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(1_999);

    let res = fixture.client.try_claim(&id);
    assert_eq!(res, Err(Ok(ContractError::NothingToClaim)));
    assert_eq!(fixture.token.balance(&fixture.beneficiary), 0);
}

#[test]
fn test_claim_at_cliff_releases_accrued_lump() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    // cliff = 2_000, duration = 5_000 -> 1_000 * 1_000 / 5_000 = 200.
    env.ledger().set_timestamp(2_000);
    let claimed = fixture.client.claim(&id);
    assert_eq!(claimed, 200);
    assert_eq!(fixture.token.balance(&fixture.beneficiary), 200);
    assert_eq!(fixture.token.balance(&fixture.contract_id), 800);

    let schedule = fixture.client.get_vesting(&id);
    assert_eq!(schedule.claimed_amount, 200);
    assert_eq!(schedule.status, VestingStatus::Active);

    // Nothing more unlocks at the same timestamp.
    assert_eq!(fixture.client.claimable_amount(&id), 0);
}

#[test]
fn test_linear_unlock_over_time_to_completion() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(2_000);
    assert_eq!(fixture.client.claim(&id), 200);

    // 2_500 / 5_000 of the total vests by timestamp 3_500.
    env.ledger().set_timestamp(3_500);
    assert_eq!(fixture.client.claimable_amount(&id), 300);
    assert_eq!(fixture.client.claim(&id), 300);

    // At end the remaining 500 is claimable.
    env.ledger().set_timestamp(6_000);
    assert_eq!(fixture.client.claim(&id), 500);

    assert_eq!(fixture.token.balance(&fixture.beneficiary), 1_000);
    assert_eq!(fixture.token.balance(&fixture.contract_id), 0);

    let schedule = fixture.client.get_vesting(&id);
    assert_eq!(schedule.claimed_amount, 1_000);
    assert_eq!(schedule.status, VestingStatus::Completed);

    // No further claims are possible.
    let res = fixture.client.try_claim(&id);
    assert_eq!(res, Err(Ok(ContractError::NothingToClaim)));
}

#[test]
fn test_claim_at_end_without_prior_claims() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(6_000);
    assert_eq!(fixture.client.claim(&id), 1_000);
    assert_eq!(fixture.token.balance(&fixture.beneficiary), 1_000);
    assert_eq!(
        fixture.client.get_vesting(&id).status,
        VestingStatus::Completed
    );
}

#[test]
fn test_claim_after_end_is_capped_at_total() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(60_000);
    assert_eq!(fixture.client.vested_amount(&id), 1_000);
    assert_eq!(fixture.client.claim(&id), 1_000);

    let res = fixture.client.try_claim(&id);
    assert_eq!(res, Err(Ok(ContractError::NothingToClaim)));
}

#[test]
fn test_claim_rounding_conserves_total() {
    let env = Env::default();
    let fixture = setup_test(&env);

    // Use a tiny duration so integer division produces non-zero remainders.
    env.ledger().set_timestamp(0);
    let id = fixture.client.create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100,
        &0,
        &0,
        &3,
    );

    env.ledger().set_timestamp(1);
    let first = fixture.client.claim(&id);
    env.ledger().set_timestamp(2);
    let second = fixture.client.claim(&id);
    env.ledger().set_timestamp(3);
    let third = fixture.client.claim(&id);

    assert_eq!(first, 33);
    assert_eq!(second, 33);
    assert_eq!(third, 34);
    assert_eq!(first + second + third, 100);
    assert_eq!(fixture.token.balance(&fixture.beneficiary), 100);
    assert_eq!(
        fixture.client.get_vesting(&id).status,
        VestingStatus::Completed
    );
}

#[test]
fn test_claim_auth_is_beneficiary() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(2_000);
    fixture.client.claim(&id);

    let auths = env.auths();
    assert!(
        auths.iter().any(|(addr, _)| addr == &fixture.beneficiary),
        "beneficiary must authorize the claim"
    );
}

#[test]
fn test_claim_unknown_schedule() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let res = fixture.client.try_claim(&999);
    assert_eq!(res, Err(Ok(ContractError::ScheduleNotFound)));
}

#[test]
#[should_panic]
fn test_claim_requires_beneficiary_auth() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(2_000);
    env.mock_auths(&[]);

    fixture.client.claim(&id);
}
