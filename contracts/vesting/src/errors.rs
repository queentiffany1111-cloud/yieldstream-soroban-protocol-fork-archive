use soroban_sdk::contracterror;

/// Errors returned by the YieldStream vesting contract.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    /// No vesting schedule exists for the supplied identifier.
    ScheduleNotFound = 1,
    /// The amount supplied is zero or negative.
    InvalidAmount = 2,
    /// The supplied start, cliff, or end timestamp is inconsistent.
    InvalidTimeRange = 3,
    /// The caller has no vested tokens available to claim.
    NothingToClaim = 4,
    /// The schedule has no unvested tokens available to claw back.
    NothingToClawBack = 5,
    /// The schedule is not active (it was already revoked or completed).
    ScheduleNotActive = 6,
    /// Checked arithmetic overflowed or underflowed.
    ArithmeticOverflow = 7,
}
