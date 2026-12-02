use super::{create_default_schedule, setup_test};
use crate::errors::ContractError;
use crate::types::VestingStatus;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_create_vesting_happy_path() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let total_amount = 500_000i128;
    let balance_before = fixture.token.balance(&fixture.creator);

    let id = fixture.client.create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &total_amount,
        &1_000,
        &2_000,
        &6_000,
    );

    // Capture auths before any read-only call resets the recorded set.
    let auths = env.auths();
    assert!(
        auths.iter().any(|(addr, _)| addr == &fixture.creator),
        "creator must authorize schedule creation"
    );

    assert_eq!(id, 1);
    assert_eq!(fixture.client.get_vesting_count(), 1);

    // Escrow is funded from the creator.
    let balance_after = fixture.token.balance(&fixture.creator);
    assert_eq!(balance_before - balance_after, total_amount);
    assert_eq!(fixture.token.balance(&fixture.contract_id), total_amount);

    let schedule = fixture.client.get_vesting(&id);
    assert_eq!(schedule.id, 1);
    assert_eq!(schedule.creator, fixture.creator);
    assert_eq!(schedule.beneficiary, fixture.beneficiary);
    assert_eq!(schedule.token, fixture.token_id);
    assert_eq!(schedule.total_amount, total_amount);
    assert_eq!(schedule.claimed_amount, 0);
    assert_eq!(schedule.start_time, 1_000);
    assert_eq!(schedule.cliff_time, 2_000);
    assert_eq!(schedule.end_time, 6_000);
    assert_eq!(schedule.created_at, 1_000);
    assert_eq!(schedule.status, VestingStatus::Active);
    assert_eq!(schedule.revoked_vested, 0);
}

#[test]
fn test_create_multiple_schedules_isolated() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let other = Address::generate(&env);
    fixture.token_admin.mint(&fixture.creator, &1_000_000);

    let first = create_default_schedule(&fixture, 100_000);
    let second = fixture.client.create_vesting(
        &fixture.creator,
        &other,
        &fixture.token_id,
        &250_000,
        &1_000,
        &3_000,
        &9_000,
    );

    assert_eq!(first, 1);
    assert_eq!(second, 2);
    assert_eq!(fixture.client.get_vesting_count(), 2);
    assert_eq!(
        fixture.client.get_vesting(&first).beneficiary,
        fixture.beneficiary
    );
    assert_eq!(fixture.client.get_vesting(&second).beneficiary, other);
    assert_eq!(fixture.token.balance(&fixture.contract_id), 350_000);
}

#[test]
fn test_create_rejects_non_positive_amount() {
    let env = Env::default();
    let fixture = setup_test(&env);

    for amount in [0i128, -1] {
        let res = fixture.client.try_create_vesting(
            &fixture.creator,
            &fixture.beneficiary,
            &fixture.token_id,
            &amount,
            &1_000,
            &2_000,
            &6_000,
        );
        assert_eq!(res, Err(Ok(ContractError::InvalidAmount)));
    }
}

#[test]
fn test_create_rejects_invalid_time_ranges() {
    let env = Env::default();
    let fixture = setup_test(&env);

    // start must be strictly before end.
    let start_after_end = fixture.client.try_create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100_000,
        &6_000,
        &6_000,
        &6_000,
    );
    assert_eq!(start_after_end, Err(Ok(ContractError::InvalidTimeRange)));

    // cliff must not precede start.
    let cliff_before_start = fixture.client.try_create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100_000,
        &3_000,
        &2_000,
        &6_000,
    );
    assert_eq!(cliff_before_start, Err(Ok(ContractError::InvalidTimeRange)));

    // cliff must not follow end.
    let cliff_after_end = fixture.client.try_create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100_000,
        &1_000,
        &7_000,
        &6_000,
    );
    assert_eq!(cliff_after_end, Err(Ok(ContractError::InvalidTimeRange)));

    // end must be in the future.
    let end_in_past = fixture.client.try_create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100_000,
        &500,
        &500,
        &1_000,
    );
    assert_eq!(end_in_past, Err(Ok(ContractError::InvalidTimeRange)));
}

#[test]
fn test_create_accepts_cliff_equal_to_end() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let id = fixture.client.create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100_000,
        &2_000,
        &5_000,
        &5_000,
    );

    let schedule = fixture.client.get_vesting(&id);
    assert_eq!(schedule.cliff_time, schedule.end_time);
    assert_eq!(schedule.status, VestingStatus::Active);
}

#[test]
#[should_panic]
fn test_create_requires_creator_auth() {
    let env = Env::default();
    let fixture = setup_test(&env);

    env.mock_auths(&[]);

    fixture.client.create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100_000,
        &1_000,
        &2_000,
        &6_000,
    );
}
