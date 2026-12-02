use crate::errors::ContractError;
use crate::types::{VestingSchedule, VestingStatus};
use crate::vesting::{claimable_amount_at, vested_amount_at, vesting_cap};
use soroban_sdk::{testutils::Address as _, Address, Env};

fn base_schedule(env: &Env) -> VestingSchedule {
    VestingSchedule {
        id: 1,
        creator: Address::generate(env),
        beneficiary: Address::generate(env),
        token: Address::generate(env),
        total_amount: 1_000,
        claimed_amount: 0,
        start_time: 0,
        cliff_time: 0,
        end_time: 1_000,
        created_at: 0,
        status: VestingStatus::Active,
        revoked_vested: 0,
    }
}

#[test]
fn test_vesting_math_overflow_is_checked() {
    let env = Env::default();
    let mut schedule = base_schedule(&env);
    schedule.total_amount = i128::MAX;
    schedule.end_time = u64::MAX;

    // total_amount * elapsed would exceed u128 and must return an error, not wrap.
    let res = vested_amount_at(&schedule, u64::MAX / 2);
    assert_eq!(res, Err(ContractError::ArithmeticOverflow));
}

#[test]
fn test_vesting_math_uses_revoked_snapshot() {
    let env = Env::default();
    let mut schedule = base_schedule(&env);
    schedule.status = VestingStatus::Revoked;
    schedule.revoked_vested = 300;
    schedule.claimed_amount = 100;

    assert_eq!(vested_amount_at(&schedule, 0), Ok(300));
    assert_eq!(vested_amount_at(&schedule, 99_999), Ok(300));
    assert_eq!(claimable_amount_at(&schedule, 0), Ok(200));
    assert_eq!(vesting_cap(&schedule), 300);
}

#[test]
fn test_vesting_math_before_start_and_at_end() {
    let env = Env::default();
    let mut schedule = base_schedule(&env);
    schedule.start_time = 100;
    schedule.cliff_time = 100;
    schedule.end_time = 1_100;

    // Before the cliff, elapsed is not computed and nothing vests.
    assert_eq!(vested_amount_at(&schedule, 50), Ok(0));
    assert_eq!(vested_amount_at(&schedule, 99), Ok(0));
    // At the end the full amount is vested.
    assert_eq!(vested_amount_at(&schedule, 1_100), Ok(1_000));
}
