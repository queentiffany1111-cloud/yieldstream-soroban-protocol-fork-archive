use crate::errors::ContractError;
use crate::types::{VestingSchedule, VestingStatus};

/// Computes the amount vested at `now` using integer arithmetic only.
///
/// Rules:
/// - Before `cliff_time`: zero.
/// - From `cliff_time` to `end_time`: `total_amount * (now - start_time) / (end_time - start_time)`,
///   so the accrued portion is released as a lump sum at the cliff and then
///   unlocks linearly.
/// - At or after `end_time`: the full `total_amount`.
/// - After revocation: the snapshot captured at clawback time.
pub fn vested_amount_at(schedule: &VestingSchedule, now: u64) -> Result<i128, ContractError> {
    if schedule.status == VestingStatus::Revoked {
        return Ok(schedule.revoked_vested);
    }

    if schedule.total_amount <= 0 {
        return Ok(0);
    }

    // The cliff gates all vesting, including any retroactive accrual.
    if now < schedule.cliff_time {
        return Ok(0);
    }

    if now >= schedule.end_time {
        return Ok(schedule.total_amount);
    }

    let duration = schedule
        .end_time
        .checked_sub(schedule.start_time)
        .ok_or(ContractError::InvalidTimeRange)?;

    // Creation rejects zero-length schedules; keep the guard defensive.
    if duration == 0 {
        return Ok(schedule.total_amount);
    }

    let elapsed = now
        .checked_sub(schedule.start_time)
        .ok_or(ContractError::InvalidTimeRange)?;

    if elapsed >= duration {
        return Ok(schedule.total_amount);
    }

    let numerator = (schedule.total_amount as u128)
        .checked_mul(elapsed as u128)
        .ok_or(ContractError::ArithmeticOverflow)?;
    let vested = numerator / (duration as u128);

    i128::try_from(vested).map_err(|_| ContractError::ArithmeticOverflow)
}

/// Returns the amount currently claimable by the beneficiary.
pub fn claimable_amount_at(schedule: &VestingSchedule, now: u64) -> Result<i128, ContractError> {
    if schedule.status == VestingStatus::Completed {
        return Ok(0);
    }

    let vested = vested_amount_at(schedule, now)?;
    if schedule.claimed_amount >= vested {
        return Ok(0);
    }

    vested
        .checked_sub(schedule.claimed_amount)
        .ok_or(ContractError::ArithmeticOverflow)
}

/// Returns the maximum amount the beneficiary can ever claim for this schedule.
///
/// For an active schedule this is the original total; once revoked, the
/// unvested balance has already been returned to the creator, so the cap
/// becomes the vested snapshot.
pub fn vesting_cap(schedule: &VestingSchedule) -> i128 {
    if schedule.status == VestingStatus::Revoked {
        schedule.revoked_vested
    } else {
        schedule.total_amount
    }
}
