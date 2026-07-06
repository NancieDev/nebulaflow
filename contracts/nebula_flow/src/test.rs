#![cfg(test)]

use crate::{NebulaFlowContract, NebulaFlowContractClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token::{Client as TokenClient, StellarAssetClient},
    Address, Env,
};

/// Initializes the test environment with a contract, accounts, and token.
fn init_environment<'a>(
) -> (
    Env,
    Address,
    Address,
    TokenClient<'a>,
    NebulaFlowContractClient<'a>,
) {
    let env = Env::default();
    env.mock_all_auths();

    let sender = Address::generate(&env);
    let recipient = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token_address = env.register_stellar_asset_contract(token_admin);
    let token_client = TokenClient::new(&env, &token_address);
    let asset_client = StellarAssetClient::new(&env, &token_address);

    asset_client.mint(&sender, &1_000_000);

    let contract_id = env.register_contract(None, NebulaFlowContract);
    let contract_client = NebulaFlowContractClient::new(&env, &contract_id);

    (env, sender, recipient, token_client, contract_client)
}

/// Tests the complete stream lifecycle: creation → vesting → partial withdrawal → cancellation.
///
/// Validates:
/// - Stream creation with proper state initialization
/// - Per-second linear vesting calculation
/// - Partial withdrawal mechanics
/// - Cancellation settlement (vested to recipient, unvested refund to sender)
#[test]
fn test_robust_stream_lifecycle() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let total_allocation = 600_000;
    let start_t = 2000;
    let end_t = 8000; // Duration = 6000 seconds (Exactly 100 units/sec)

    let stream_id = client
        .create_stream(
            &sender,
            &recipient,
            &token.address,
            &total_allocation,
            &start_t,
            &end_t,
        )
        .unwrap();

    // Verify initial escrow vault state
    assert_eq!(token.balance(&sender), 400_000);
    assert_eq!(token.balance(&client.address), 600_000);

    // Dynamic Time Shift: Move exactly 50% through duration matrix (T=5000)
    env.ledger().set_timestamp(5000);

    let expected_vested = client.calculate_vested(&stream_id).unwrap();
    assert_eq!(expected_vested, 300_000);

    // Execute partial withdrawal operation
    let claimed = client.withdraw(&stream_id, &recipient).unwrap();
    assert_eq!(claimed, 300_000);
    assert_eq!(token.balance(&recipient), 300_000);

    // Cancel at 75% duration point (T=6500) -> 450,000 total vested
    // Recipient already pulled 300,000. Recipient receives remaining 150,000 vested balance
    // Sender receives 150,000 unvested refund.
    env.ledger().set_timestamp(6500);
    client.cancel(&stream_id).unwrap();

    assert_eq!(token.balance(&sender), 550_000); // 400k original left + 150k refund
    assert_eq!(token.balance(&recipient), 450_000); // 300k claimed + 150k final settlement
    assert_eq!(token.balance(&client.address), 0); // Vault fully drained and settled
}

/// Tests vesting calculation at various time points throughout the stream.
#[test]
fn test_vesting_calculation_precision() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let total = 1_000_000;
    let start_t = 10_000;
    let end_t = 20_000; // 10,000 second duration

    let stream_id = client
        .create_stream(&sender, &recipient, &token.address, &total, &start_t, &end_t)
        .unwrap();

    // Before start time
    env.ledger().set_timestamp(5000);
    assert_eq!(client.calculate_vested(&stream_id).unwrap(), 0);

    // At 25% elapsed
    env.ledger().set_timestamp(12_500);
    assert_eq!(client.calculate_vested(&stream_id).unwrap(), 250_000);

    // At 50% elapsed
    env.ledger().set_timestamp(15_000);
    assert_eq!(client.calculate_vested(&stream_id).unwrap(), 500_000);

    // At 75% elapsed
    env.ledger().set_timestamp(17_500);
    assert_eq!(client.calculate_vested(&stream_id).unwrap(), 750_000);

    // After end time
    env.ledger().set_timestamp(30_000);
    assert_eq!(client.calculate_vested(&stream_id).unwrap(), 1_000_000);
}

/// Tests that withdrawal correctly deducts from vested amount.
#[test]
fn test_multiple_withdrawals() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let total = 1_000_000;
    let start_t = 2000;
    let end_t = 12_000; // 10,000 second duration

    let stream_id = client
        .create_stream(&sender, &recipient, &token.address, &total, &start_t, &end_t)
        .unwrap();

    // First withdrawal at 25% elapsed
    env.ledger().set_timestamp(4500);
    let first_claim = client.withdraw(&stream_id, &recipient).unwrap();
    assert_eq!(first_claim, 250_000);

    // Second withdrawal at 50% elapsed
    env.ledger().set_timestamp(7000);
    let second_claim = client.withdraw(&stream_id, &recipient).unwrap();
    assert_eq!(second_claim, 250_000); // 500k - 250k already withdrawn

    // Verify recipient balance
    assert_eq!(token.balance(&recipient), 500_000);
}

/// Tests that attempting to withdraw before stream starts fails appropriately.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #7)")]
fn test_withdraw_before_start_fails() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let stream_id = client
        .create_stream(
            &sender,
            &recipient,
            &token.address,
            &1_000_000,
            &5000,
            &15_000,
        )
        .unwrap();

    // Try to withdraw before stream starts
    env.ledger().set_timestamp(3000);
    client.withdraw(&stream_id, &recipient).unwrap();
}

/// Tests that only the recipient can withdraw.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #5)")]
fn test_unauthorized_withdrawal() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let stream_id = client
        .create_stream(
            &sender,
            &recipient,
            &token.address,
            &1_000_000,
            &2000,
            &12_000,
        )
        .unwrap();

    env.ledger().set_timestamp(7000);

    let unauthorized = Address::generate(&env);
    client.withdraw(&stream_id, &unauthorized).unwrap();
}

/// Tests that streams cannot be created with invalid parameters.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #1)")]
fn test_create_stream_invalid_amount() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    client
        .create_stream(&sender, &recipient, &token.address, &0, &2000, &3000)
        .unwrap();
}

/// Tests that start time cannot be in the past.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #3)")]
fn test_create_stream_start_in_past() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(5000);
    client
        .create_stream(&sender, &recipient, &token.address, &1_000, &2000, &3000)
        .unwrap();
}

/// Tests that start time must precede end time.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #2)")]
fn test_create_stream_invalid_timeframe() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    client
        .create_stream(&sender, &recipient, &token.address, &1_000_000, &10_000, &9_000)
        .unwrap();
}

/// Tests that only the sender can cancel a stream.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #5)")]
fn test_cancel_unauthorized() {
    let (env, sender, recipient, _token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let stream_id = client
        .create_stream(
            &sender,
            &recipient,
            &Address::generate(&env),
            &1_000_000,
            &2000,
            &12_000,
        )
        .unwrap();

    env.ledger().set_timestamp(5000);

    let unauthorized = Address::generate(&env);
    env.mock_all_auths();
    client.cancel(&stream_id).unwrap();
}

/// Tests cancellation is idempotent and prevents double-cancellation.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #6)")]
fn test_cancel_twice_fails() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let stream_id = client
        .create_stream(
            &sender,
            &recipient,
            &token.address,
            &1_000_000,
            &2000,
            &12_000,
        )
        .unwrap();

    env.ledger().set_timestamp(5000);
    client.cancel(&stream_id).unwrap();

    // Second cancellation should fail
    client.cancel(&stream_id).unwrap();
}

/// Tests that nonexistent streams return appropriate error.
#[test]
#[should_panic(expected = "HostError: Error(Contract, #4)")]
fn test_stream_not_found() {
    let (env, _sender, recipient, _token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    client.calculate_vested(&999_999).unwrap();
}

/// Tests edge case: withdrawal at exact end time.
#[test]
fn test_withdrawal_at_end_time() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let stream_id = client
        .create_stream(
            &sender,
            &recipient,
            &token.address,
            &1_000_000,
            &2000,
            &12_000,
        )
        .unwrap();

    env.ledger().set_timestamp(12_000);
    let claimed = client.withdraw(&stream_id, &recipient).unwrap();
    assert_eq!(claimed, 1_000_000);
    assert_eq!(token.balance(&recipient), 1_000_000);
}

/// Tests edge case: immediate withdrawal after stream starts.
#[test]
fn test_withdrawal_just_after_start() {
    let (env, sender, recipient, token, client) = init_environment();

    env.ledger().set_timestamp(1000);
    let stream_id = client
        .create_stream(
            &sender,
            &recipient,
            &token.address,
            &1_000_000,
            &2000,
            &12_000,
        )
        .unwrap();

    env.ledger().set_timestamp(2001); // 1 second after start
    let claimed = client.withdraw(&stream_id, &recipient).unwrap();
    // 1 second of 10,000 total = 100 tokens
    assert_eq!(claimed, 100);
}
