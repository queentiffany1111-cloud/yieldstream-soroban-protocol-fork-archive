use super::{create_default_schedule, setup_test};
use crate::errors::ContractError;
use soroban_sdk::{testutils::Ledger, Env};

#[test]
fn test_vested_and_claimable_views_across_timeline() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(1_500);
    assert_eq!(fixture.client.vested_amount(&id), 0);
    assert_eq!(fixture.client.claimable_amount(&id), 0);

    env.ledger().set_timestamp(2_000);
    assert_eq!(fixture.client.vested_amount(&id), 200);
    assert_eq!(fixture.client.claimable_amount(&id), 200);

    env.ledger().set_timestamp(3_500);
    assert_eq!(fixture.client.vested_amount(&id), 500);
    assert_eq!(fixture.client.claimable_amount(&id), 500);

    env.ledger().set_timestamp(6_000);
    assert_eq!(fixture.client.vested_amount(&id), 1_000);
    assert_eq!(fixture.client.claimable_amount(&id), 1_000);

    env.ledger().set_timestamp(60_000);
    assert_eq!(fixture.client.vested_amount(&id), 1_000);
    assert_eq!(fixture.client.claimable_amount(&id), 1_000);
}

#[test]
fn test_views_after_partial_claim() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(3_500);
    assert_eq!(fixture.client.claim(&id), 500);

    assert_eq!(fixture.client.vested_amount(&id), 500);
    assert_eq!(fixture.client.claimable_amount(&id), 0);

    env.ledger().set_timestamp(6_000);
    assert_eq!(fixture.client.vested_amount(&id), 1_000);
    assert_eq!(fixture.client.claimable_amount(&id), 500);
}

#[test]
fn test_pure_cliff_schedule_vests_only_at_end() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let id = fixture.client.create_vesting(
        &fixture.creator,
        &fixture.beneficiary,
        &fixture.token_id,
        &100,
        &2_000,
        &5_000,
        &5_000,
    );

    env.ledger().set_timestamp(4_999);
    assert_eq!(fixture.client.vested_amount(&id), 0);
    assert_eq!(fixture.client.claimable_amount(&id), 0);

    env.ledger().set_timestamp(5_000);
    assert_eq!(fixture.client.vested_amount(&id), 100);
    assert_eq!(fixture.client.claimable_amount(&id), 100);
}

#[test]
fn test_get_vesting_unknown_schedule() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let res = fixture.client.try_get_vesting(&999);
    assert_eq!(res, Err(Ok(ContractError::ScheduleNotFound)));
}

#[test]
fn test_get_vesting_count_tracks_creations() {
    let env = Env::default();
    let fixture = setup_test(&env);
    assert_eq!(fixture.client.get_vesting_count(), 0);

    create_default_schedule(&fixture, 100_000);
    create_default_schedule(&fixture, 200_000);

    assert_eq!(fixture.client.get_vesting_count(), 2);
}
