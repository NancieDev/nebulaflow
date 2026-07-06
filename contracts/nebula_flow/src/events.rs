use soroban_sdk::{symbol_short, Address, Env, Symbol};

/// Emits a structured event when a new capital stream is initialized.
///
/// This event captures the complete stream inception parameters and is
/// deterministically emitted for subgraph indexing and off-chain event listening.
///
/// # Arguments
/// * `env` - Soroban environment
/// * `stream_id` - Unique stream identifier
/// * `sender` - Address funding the stream
/// * `recipient` - Address receiving the vested tokens
/// * `token` - Stellar asset contract address
/// * `amount` - Total allocation amount
pub fn emit_stream_created(
    env: &Env,
    stream_id: u64,
    sender: &Address,
    recipient: &Address,
    token: &Address,
    amount: i128,
) {
    let topics = (
        Symbol::new(env, "stream_created"),
        stream_id,
        sender.clone(),
    );
    env.events()
        .publish(topics, (recipient.clone(), token.clone(), amount));
}

/// Emits a structured event upon a successful withdrawal claim.
///
/// Records the withdrawal event with stream ID, claimant address, and
/// amount withdrawn for audit trail and event indexing.
///
/// # Arguments
/// * `env` - Soroban environment
/// * `stream_id` - Unique stream identifier
/// * `claimant` - Address performing the withdrawal
/// * `amount` - Amount withdrawn
pub fn emit_withdrawal(env: &Env, stream_id: u64, claimant: &Address, amount: i128) {
    let topics = (symbol_short!("claimed"), stream_id, claimant.clone());
    env.events().publish(topics, amount);
}

/// Emits a structured event when an active stream is terminated.
///
/// Captures the final settlement details: amount refunded to sender and
/// vested payout delivered to recipient.
///
/// # Arguments
/// * `env` - Soroban environment
/// * `stream_id` - Unique stream identifier
/// * `sender` - Original stream creator
/// * `refunded` - Amount returned to sender
/// * `vested_payout` - Amount delivered to recipient
pub fn emit_cancellation(
    env: &Env,
    stream_id: u64,
    sender: &Address,
    refunded: i128,
    vested_payout: i128,
) {
    let topics = (symbol_short!("canceled"), stream_id, sender.clone());
    env.events().publish(topics, (refunded, vested_payout));
}
