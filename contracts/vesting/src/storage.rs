use crate::errors::ContractError;
use crate::types::{DataKey, VestingSchedule};
use soroban_sdk::Env;

/// Ledger constants for TTL management (~5 seconds per ledger on Stellar).
pub const DAY_IN_LEDGERS: u32 = 17_280;

/// Instance lifetime target: ~30 days.
pub const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
/// Instance threshold before extending TTL: ~29 days.
pub const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

/// Persistent storage lifetime target: ~120 days.
pub const PERSISTENT_BUMP_AMOUNT: u32 = 120 * DAY_IN_LEDGERS;
/// Persistent storage threshold before extending TTL: ~90 days.
pub const PERSISTENT_LIFETIME_THRESHOLD: u32 = PERSISTENT_BUMP_AMOUNT - (30 * DAY_IN_LEDGERS);

/// Extends the TTL of the contract instance storage.
pub fn bump_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);
}

/// Extends the TTL of a specific schedule record in persistent storage.
pub fn bump_schedule(env: &Env, id: u32) {
    let key = DataKey::Schedule(id);
    env.storage().persistent().extend_ttl(
        &key,
        PERSISTENT_LIFETIME_THRESHOLD,
        PERSISTENT_BUMP_AMOUNT,
    );
}

/// Gets the total number of schedules created so far.
pub fn get_schedule_count(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::ScheduleCount)
        .unwrap_or(0)
}

/// Updates the total schedule count and extends instance TTL.
pub fn set_schedule_count(env: &Env, count: u32) {
    env.storage()
        .instance()
        .set(&DataKey::ScheduleCount, &count);
    bump_instance(env);
}

/// Reserves and returns the next sequential schedule identifier.
pub fn next_schedule_id(env: &Env) -> Result<u32, ContractError> {
    let next_id = get_schedule_count(env)
        .checked_add(1)
        .ok_or(ContractError::ArithmeticOverflow)?;
    set_schedule_count(env, next_id);
    Ok(next_id)
}

/// Retrieves a schedule by ID, extending its TTL when found.
pub fn get_schedule(env: &Env, id: u32) -> Result<VestingSchedule, ContractError> {
    let key = DataKey::Schedule(id);
    let schedule: VestingSchedule = env
        .storage()
        .persistent()
        .get(&key)
        .ok_or(ContractError::ScheduleNotFound)?;
    bump_schedule(env, id);
    Ok(schedule)
}

/// Saves a schedule in persistent storage and extends its TTL.
pub fn set_schedule(env: &Env, schedule: &VestingSchedule) {
    let key = DataKey::Schedule(schedule.id);
    env.storage().persistent().set(&key, schedule);
    bump_schedule(env, schedule.id);
}
