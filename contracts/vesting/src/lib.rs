#![no_std]
// Soroban entrypoints take ledger-typed arguments that the generated client
// mirrors one-for-one; splitting them into a struct would complicate the ABI.
#![allow(clippy::too_many_arguments)]

pub mod errors;
pub mod events;
pub mod storage;
pub mod types;
pub mod vesting;

#[cfg(test)]
mod test;

use errors::ContractError;
use soroban_sdk::{contract, contractimpl, token, Address, Env};
use types::{VestingSchedule, VestingStatus};

/// YieldStream token vesting contract: cliff + linear unlock with creator clawback.
#[contract]
pub struct YieldStreamVesting;

#[contractimpl]
impl YieldStreamVesting {
    /// Creates and funds a cliff-and-linear vesting schedule.
    ///
    /// `total_amount` is transferred from `creator` into the contract. Vesting
    /// is zero until `cliff_time`, then unlocks linearly from `start_time` to
    /// `end_time`. `cliff_time` must fall within `[start_time, end_time]` and
    /// `end_time` must be in the future.
    pub fn create_vesting(
        env: Env,
        creator: Address,
        beneficiary: Address,
        token: Address,
        total_amount: i128,
        start_time: u64,
        cliff_time: u64,
        end_time: u64,
    ) -> Result<u32, ContractError> {
        creator.require_auth();

        if total_amount <= 0 {
            return Err(ContractError::InvalidAmount);
        }

        let now = env.ledger().timestamp();
        if start_time >= end_time
            || cliff_time < start_time
            || cliff_time > end_time
            || end_time <= now
        {
            return Err(ContractError::InvalidTimeRange);
        }

        let id = storage::next_schedule_id(&env)?;
        let schedule = VestingSchedule {
            id,
            creator: creator.clone(),
            beneficiary: beneficiary.clone(),
            token: token.clone(),
            total_amount,
            claimed_amount: 0,
            start_time,
            cliff_time,
            end_time,
            created_at: now,
            status: VestingStatus::Active,
            revoked_vested: 0,
        };

        // Effects before the token interaction.
        storage::set_schedule(&env, &schedule);

        let contract_address = env.current_contract_address();
        token::Client::new(&env, &token).transfer(&creator, &contract_address, &total_amount);

        events::vesting_created(&env, &schedule);

        Ok(id)
    }

    /// Claims the currently vested, unclaimed balance for the beneficiary.
    ///
    /// Returns the amount transferred. Reverts with `NothingToClaim` before the
    /// cliff, after full completion, or when there is nothing new to release.
    pub fn claim(env: Env, vesting_id: u32) -> Result<i128, ContractError> {
        let mut schedule = storage::get_schedule(&env, vesting_id)?;
        schedule.beneficiary.require_auth();

        if schedule.status == VestingStatus::Completed {
            return Err(ContractError::NothingToClaim);
        }

        let now = env.ledger().timestamp();
        let vested = vesting::vested_amount_at(&schedule, now)?;
        let claimable = vested
            .checked_sub(schedule.claimed_amount)
            .ok_or(ContractError::ArithmeticOverflow)?;

        if claimable <= 0 {
            return Err(ContractError::NothingToClaim);
        }

        schedule.claimed_amount = schedule
            .claimed_amount
            .checked_add(claimable)
            .ok_or(ContractError::ArithmeticOverflow)?;

        if schedule.claimed_amount >= vesting::vesting_cap(&schedule) {
            schedule.status = VestingStatus::Completed;
        }

        // Effects before the token interaction.
        storage::set_schedule(&env, &schedule);

        let contract_address = env.current_contract_address();
        token::Client::new(&env, &schedule.token).transfer(
            &contract_address,
            &schedule.beneficiary,
            &claimable,
        );

        events::vesting_claimed(
            &env,
            vesting_id,
            &schedule.beneficiary,
            claimable,
            schedule.claimed_amount,
        );

        Ok(claimable)
    }

    /// Claws back the unvested balance of an active schedule to the creator.
    ///
    /// Already vested tokens stay claimable by the beneficiary. Returns the
    /// amount returned to the creator. Reverts with `NothingToClawBack` once the
    /// schedule is fully vested, and `ScheduleNotActive` if it was already
    /// revoked or completed.
    pub fn clawback(env: Env, vesting_id: u32) -> Result<i128, ContractError> {
        let mut schedule = storage::get_schedule(&env, vesting_id)?;
        schedule.creator.require_auth();

        if schedule.status != VestingStatus::Active {
            return Err(ContractError::ScheduleNotActive);
        }

        let now = env.ledger().timestamp();
        let vested = vesting::vested_amount_at(&schedule, now)?;
        let unvested = schedule
            .total_amount
            .checked_sub(vested)
            .ok_or(ContractError::ArithmeticOverflow)?;

        if unvested <= 0 {
            return Err(ContractError::NothingToClawBack);
        }

        schedule.status = VestingStatus::Revoked;
        schedule.revoked_vested = vested;

        // Effects before the token interaction.
        storage::set_schedule(&env, &schedule);

        let contract_address = env.current_contract_address();
        token::Client::new(&env, &schedule.token).transfer(
            &contract_address,
            &schedule.creator,
            &unvested,
        );

        events::vesting_clawed_back(&env, vesting_id, &schedule.creator, unvested, vested);

        Ok(unvested)
    }

    /// View: returns the full schedule record.
    pub fn get_vesting(env: Env, vesting_id: u32) -> Result<VestingSchedule, ContractError> {
        storage::get_schedule(&env, vesting_id)
    }

    /// View: returns the total number of schedules created.
    pub fn get_vesting_count(env: Env) -> u32 {
        storage::get_schedule_count(&env)
    }

    /// View: returns the amount vested at the current ledger timestamp.
    pub fn vested_amount(env: Env, vesting_id: u32) -> Result<i128, ContractError> {
        let schedule = storage::get_schedule(&env, vesting_id)?;
        vesting::vested_amount_at(&schedule, env.ledger().timestamp())
    }

    /// View: returns the amount currently claimable by the beneficiary.
    pub fn claimable_amount(env: Env, vesting_id: u32) -> Result<i128, ContractError> {
        let schedule = storage::get_schedule(&env, vesting_id)?;
        vesting::claimable_amount_at(&schedule, env.ledger().timestamp())
    }
}
