use super::{create_default_schedule, setup_test};
use crate::errors::ContractError;
use crate::types::VestingStatus;
use soroban_sdk::{testutils::Ledger, Env};

#[test]
fn test_clawback_before_cliff_returns_everything() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let balance_before = fixture.token.balance(&fixture.creator);
    let id = create_default_schedule(&fixture, 1_000);
    assert_eq!(
        fixture.token.balance(&fixture.creator),
        balance_before - 1_000
    );

    env.ledger().set_timestamp(1_500);
    let returned = fixture.client.clawback(&id);
    assert_eq!(returned, 1_000);
    assert_eq!(fixture.token.balance(&fixture.creator), balance_before);
    assert_eq!(fixture.token.balance(&fixture.contract_id), 0);

    let schedule = fixture.client.get_vesting(&id);
    assert_eq!(schedule.status, VestingStatus::Revoked);
    assert_eq!(schedule.revoked_vested, 0);
    assert_eq!(fixture.client.claimable_amount(&id), 0);

    let res = fixture.client.try_claim(&id);
    assert_eq!(res, Err(Ok(ContractError::NothingToClaim)));
}

#[test]
fn test_clawback_mid_stream_preserves_vested() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let balance_before = fixture.token.balance(&fixture.creator);
    let id = create_default_schedule(&fixture, 1_000);

    // At 2_500, 1_500 / 5_000 of the schedule has vested: 300.
    env.ledger().set_timestamp(2_500);
    let returned = fixture.client.clawback(&id);
    assert_eq!(returned, 700);
    assert_eq!(
        fixture.token.balance(&fixture.creator),
        balance_before - 300
    );
    assert_eq!(fixture.token.balance(&fixture.contract_id), 300);

    let schedule = fixture.client.get_vesting(&id);
    assert_eq!(schedule.status, VestingStatus::Revoked);
    assert_eq!(schedule.revoked_vested, 300);
    assert_eq!(fixture.client.claimable_amount(&id), 300);

    // The beneficiary can still claim the vested snapshot, then nothing more.
    assert_eq!(fixture.client.claim(&id), 300);
    assert_eq!(fixture.token.balance(&fixture.beneficiary), 300);
    assert_eq!(fixture.token.balance(&fixture.contract_id), 0);
    assert_eq!(
        fixture.client.get_vesting(&id).status,
        VestingStatus::Completed
    );

    let res = fixture.client.try_claim(&id);
    assert_eq!(res, Err(Ok(ContractError::NothingToClaim)));
}

#[test]
fn test_clawback_after_partial_claim_preserves_vested_remainder() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(2_000);
    assert_eq!(fixture.client.claim(&id), 200);

    // Vested is 300 at 2_500; claimed is 200; unvested is 700.
    env.ledger().set_timestamp(2_500);
    assert_eq!(fixture.client.clawback(&id), 700);

    let schedule = fixture.client.get_vesting(&id);
    assert_eq!(schedule.revoked_vested, 300);
    assert_eq!(schedule.claimed_amount, 200);

    assert_eq!(fixture.client.claim(&id), 100);
    assert_eq!(fixture.client.claimable_amount(&id), 0);
    assert_eq!(fixture.token.balance(&fixture.beneficiary), 300);
}

#[test]
fn test_clawback_at_full_vest_fails() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(6_000);

    let res = fixture.client.try_clawback(&id);
    assert_eq!(res, Err(Ok(ContractError::NothingToClawBack)));
}

#[test]
fn test_clawback_twice_fails() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(2_500);
    fixture.client.clawback(&id);

    let res = fixture.client.try_clawback(&id);
    assert_eq!(res, Err(Ok(ContractError::ScheduleNotActive)));
}

#[test]
fn test_clawback_auth_is_creator() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(2_500);
    fixture.client.clawback(&id);

    let auths = env.auths();
    assert!(
        auths.iter().any(|(addr, _)| addr == &fixture.creator),
        "creator must authorize the clawback"
    );
}

#[test]
fn test_clawback_unknown_schedule() {
    let env = Env::default();
    let fixture = setup_test(&env);

    let res = fixture.client.try_clawback(&999);
    assert_eq!(res, Err(Ok(ContractError::ScheduleNotFound)));
}

#[test]
#[should_panic]
fn test_clawback_requires_creator_auth() {
    let env = Env::default();
    let fixture = setup_test(&env);
    let id = create_default_schedule(&fixture, 1_000);

    env.ledger().set_timestamp(2_500);
    env.mock_auths(&[]);

    fixture.client.clawback(&id);
}
