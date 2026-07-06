pub mod errors;
pub mod events;
pub mod storage;
pub mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, token, Address, Env};
use errors::NebulaFlowError;
use storage::{get_next_stream_id, load_stream, save_stream};
use types::Stream;

#[contract]
pub struct NebulaFlowContract;

#[contractimpl]
impl NebulaFlowContract {
    /// Initializes a continuous, real-time token streaming allocation schedule.
    ///
    /// Creates a new stream with linear vesting from `start_time` to `end_time`.
    /// The sender's tokens are locked in the contract and released progressively
    /// to the recipient based on elapsed time.
    ///
    /// # Arguments
    /// * `sender` - Address funding and creating the stream (must authenticate)
    /// * `recipient` - Address receiving the vested tokens
    /// * `token` - Stellar asset contract address
    /// * `amount` - Total tokens to stream (in base units)
    /// * `start_time` - Unix timestamp when vesting begins (cannot be in past)
    /// * `end_time` - Unix timestamp when vesting completes (must be > start_time)
    ///
    /// # Returns
    /// Unique stream identifier
    ///
    /// # Errors
    /// * `InvalidAmount` - Amount must be positive
    /// * `InvalidTimeframe` - Start time must precede end time
    /// * `StartTimeInPast` - Start time cannot be before current ledger time
    pub fn create_stream(
        env: Env,
        sender: Address,
        recipient: Address,
        token: Address,
        amount: i128,
        start_time: u64,
        end_time: u64,
    ) -> Result<u64, NebulaFlowError> {
        sender.require_auth();

        if amount <= 0 {
            return Err(NebulaFlowError::InvalidAmount);
        }
        if start_time >= end_time {
            return Err(NebulaFlowError::InvalidTimeframe);
        }
        if start_time < env.ledger().timestamp() {
            return Err(NebulaFlowError::StartTimeInPast);
        }

        // Execute deterministic token locking escrow deposit into contract vault
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&sender, &env.current_contract_address(), &amount);

        let stream_id = get_next_stream_id(&env);
        let stream_payload = Stream {
            sender: sender.clone(),
            recipient: recipient.clone(),
            token: token.clone(),
            total_amount: amount,
            start_time,
            end_time,
            withdrawn_amount: 0,
            is_cancelled: false,
        };

        save_stream(&env, stream_id, &stream_payload);
        events::emit_stream_created(&env, stream_id, &sender, &recipient, &token, amount);

        Ok(stream_id)
    }

    /// Calculates the exact liquid capital currently vested via second-by-second linear interpolation.
    ///
    /// Returns the total amount that has been vested at the current ledger time,
    /// regardless of how much has already been withdrawn.
    ///
    /// # Arguments
    /// * `stream_id` - Unique stream identifier
    ///
    /// # Returns
    /// Amount vested to date (in base units)
    ///
    /// # Errors
    /// * `StreamNotFound` - Stream does not exist
    /// * `MathOverflow` - Arithmetic overflow during calculation
    pub fn calculate_vested(env: Env, stream_id: u64) -> Result<i128, NebulaFlowError> {
        let stream = load_stream(&env, stream_id)?;
        let current_time = env.ledger().timestamp();

        if current_time <= stream.start_time {
            return Ok(0);
        }
        if current_time >= stream.end_time {
            return Ok(stream.total_amount);
        }

        let elapsed = (current_time - stream.start_time) as u128;
        let duration = (stream.end_time - stream.start_time) as u128;

        // Perform safe wide integer scaling multiplication to eliminate precision loss or overflow
        let total_vested = elapsed
            .checked_mul(stream.total_amount as u128)
            .ok_or(NebulaFlowError::MathOverflow)?
            .checked_div(duration)
            .ok_or(NebulaFlowError::MathOverflow)? as i128;

        Ok(total_vested)
    }

    /// Withdraws currently unlocked, vested funds to the beneficiary's wallet.
    ///
    /// Calculates withdrawable amount (vested but unclaimed) and transfers to recipient.
    /// Only the designated recipient can withdraw, and only after start_time.
    ///
    /// # Arguments
    /// * `stream_id` - Unique stream identifier
    /// * `claimant` - Address claiming funds (must be the recipient, must authenticate)
    ///
    /// # Returns
    /// Amount withdrawn (in base units)
    ///
    /// # Errors
    /// * `StreamNotFound` - Stream does not exist
    /// * `Unauthorized` - Claimant is not the recipient
    /// * `StreamAlreadyCancelled` - Stream has been terminated
    /// * `StreamNotStarted` - Current time is before start_time
    /// * `ZeroWithdrawableBalance` - No funds available to claim
    /// * `MathOverflow` - Arithmetic overflow during calculation
    pub fn withdraw(env: Env, stream_id: u64, claimant: Address) -> Result<i128, NebulaFlowError> {
        claimant.require_auth();
        let mut stream = load_stream(&env, stream_id)?;

        if claimant != stream.recipient {
            return Err(NebulaFlowError::Unauthorized);
        }
        if stream.is_cancelled {
            return Err(NebulaFlowError::StreamAlreadyCancelled);
        }
        if env.ledger().timestamp() <= stream.start_time {
            return Err(NebulaFlowError::StreamNotStarted);
        }

        let total_vested = Self::calculate_vested(env.clone(), stream_id)?;
        let withdrawable = total_vested
            .checked_sub(stream.withdrawn_amount)
            .ok_or(NebulaFlowError::MathOverflow)?;

        if withdrawable <= 0 {
            return Err(NebulaFlowError::ZeroWithdrawableBalance);
        }

        stream.withdrawn_amount = stream
            .withdrawn_amount
            .checked_add(withdrawable)
            .ok_or(NebulaFlowError::MathOverflow)?;

        save_stream(&env, stream_id, &stream);

        let token_client = token::Client::new(&env, &stream.token);
        token_client.transfer(
            &env.current_contract_address(),
            &stream.recipient,
            &withdrawable,
        );

        events::emit_withdrawal(&env, stream_id, &claimant, withdrawable);
        Ok(withdrawable)
    }

    /// Terminates an active schedule immediately, settling vested tokens to recipient and refunding remainder to sender.
    ///
    /// Upon cancellation:
    /// - Any vested-but-unclaimed funds are transferred to recipient
    /// - All unvested remainder is refunded to sender
    /// - Stream is marked as terminated
    ///
    /// # Arguments
    /// * `stream_id` - Unique stream identifier
    ///
    /// # Errors
    /// * `StreamNotFound` - Stream does not exist
    /// * `Unauthorized` - Caller is not the original sender
    /// * `StreamAlreadyCancelled` - Stream has already been terminated
    /// * `MathOverflow` - Arithmetic overflow during calculation
    pub fn cancel(env: Env, stream_id: u64) -> Result<(), NebulaFlowError> {
        let mut stream = load_stream(&env, stream_id)?;
        stream.sender.require_auth();

        if stream.is_cancelled {
            return Err(NebulaFlowError::StreamAlreadyCancelled);
        }

        let total_vested = Self::calculate_vested(env.clone(), stream_id)?;
        let unwithdrawn_vested = total_vested
            .checked_sub(stream.withdrawn_amount)
            .ok_or(NebulaFlowError::MathOverflow)?;

        let refund_amount = stream
            .total_amount
            .checked_sub(total_vested)
            .ok_or(NebulaFlowError::MathOverflow)?;

        stream.is_cancelled = true;
        stream.withdrawn_amount = total_vested;
        save_stream(&env, stream_id, &stream);

        let token_client = token::Client::new(&env, &stream.token);

        if unwithdrawn_vested > 0 {
            token_client.transfer(
                &env.current_contract_address(),
                &stream.recipient,
                &unwithdrawn_vested,
            );
        }
        if refund_amount > 0 {
            token_client.transfer(
                &env.current_contract_address(),
                &stream.sender,
                &refund_amount,
            );
        }

        events::emit_cancellation(&env, stream_id, &stream.sender, refund_amount, unwithdrawn_vested);
        Ok(())
    }
}
