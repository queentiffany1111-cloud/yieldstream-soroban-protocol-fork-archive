use crate::types::VestingSchedule;
use soroban_sdk::{contracttype, symbol_short, Address, Env};

/// Payload emitted when a new vesting schedule is created and funded.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VestingCreated {
    /// Address that funded the schedule.
    pub creator: Address,
    /// Address entitled to the vested tokens.
    pub beneficiary: Address,
    /// Asset contract holding the escrow.
    pub token: Address,
    /// Amount escrowed at creation.
    pub total_amount: i128,
    /// Timestamp when linear vesting begins.
    pub start_time: u64,
    /// Timestamp before which nothing is claimable.
    pub cliff_time: u64,
    /// Timestamp when the full amount is vested.
    pub end_time: u64,
}

/// Payload emitted when a beneficiary claims vested tokens.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VestingClaimed {
    /// Address that received the tokens.
    pub beneficiary: Address,
    /// Amount transferred in this claim.
    pub amount: i128,
    /// Cumulative amount claimed from the schedule.
    pub claimed_total: i128,
}

/// Payload emitted when a creator claws back unvested tokens.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VestingClawedBack {
    /// Address that received the unvested tokens.
    pub creator: Address,
    /// Amount returned to the creator.
    pub unvested_amount: i128,
    /// Amount that remained vested and claimable by the beneficiary.
    pub vested_at_clawback: i128,
}

/// Emits a `vest_new` event for a newly created schedule.
pub fn vesting_created(env: &Env, schedule: &VestingSchedule) {
    let topics = (symbol_short!("vest_new"), schedule.id);
    let data = VestingCreated {
        creator: schedule.creator.clone(),
        beneficiary: schedule.beneficiary.clone(),
        token: schedule.token.clone(),
        total_amount: schedule.total_amount,
        start_time: schedule.start_time,
        cliff_time: schedule.cliff_time,
        end_time: schedule.end_time,
    };
    env.events().publish(topics, data);
}

/// Emits a `vest_clm` event for a beneficiary claim.
pub fn vesting_claimed(
    env: &Env,
    vesting_id: u32,
    beneficiary: &Address,
    amount: i128,
    claimed_total: i128,
) {
    let topics = (symbol_short!("vest_clm"), vesting_id, beneficiary.clone());
    let data = VestingClaimed {
        beneficiary: beneficiary.clone(),
        amount,
        claimed_total,
    };
    env.events().publish(topics, data);
}

/// Emits a `vest_back` event for a creator clawback.
pub fn vesting_clawed_back(
    env: &Env,
    vesting_id: u32,
    creator: &Address,
    unvested_amount: i128,
    vested_at_clawback: i128,
) {
    let topics = (symbol_short!("vest_back"), vesting_id, creator.clone());
    let data = VestingClawedBack {
        creator: creator.clone(),
        unvested_amount,
        vested_at_clawback,
    };
    env.events().publish(topics, data);
}
