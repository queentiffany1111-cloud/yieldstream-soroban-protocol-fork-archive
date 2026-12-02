use soroban_sdk::{contracttype, Address};

/// Lifecycle state of a vesting schedule.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum VestingStatus {
    /// Tokens are vesting linearly; claims and clawback are available.
    Active = 0,
    /// The creator clawed back the unvested balance; vested tokens remain claimable.
    Revoked = 1,
    /// Every token owed to the beneficiary has been claimed.
    Completed = 2,
}

/// A single cliff-and-linear vesting schedule funded by a creator.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VestingSchedule {
    /// Unique sequential schedule identifier.
    pub id: u32,
    /// Address that funded the schedule and may claw back unvested tokens.
    pub creator: Address,
    /// Address entitled to the vested tokens.
    pub beneficiary: Address,
    /// Stellar asset contract holding the escrowed tokens.
    pub token: Address,
    /// Total amount escrowed at creation.
    pub total_amount: i128,
    /// Cumulative amount already transferred to the beneficiary.
    pub claimed_amount: i128,
    /// Timestamp at which linear vesting begins.
    pub start_time: u64,
    /// Timestamp before which nothing is claimable.
    pub cliff_time: u64,
    /// Timestamp at which the full amount is vested.
    pub end_time: u64,
    /// Ledger timestamp when the schedule was created.
    pub created_at: u64,
    /// Current lifecycle state.
    pub status: VestingStatus,
    /// Vested snapshot captured at clawback time (zero unless revoked).
    pub revoked_vested: i128,
}

/// Storage keys for the vesting contract.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Instance key: total number of schedules created.
    ScheduleCount,
    /// Persistent key: schedule metadata by identifier.
    Schedule(u32),
}
