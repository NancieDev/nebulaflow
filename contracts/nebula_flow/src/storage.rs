use soroban_sdk::Env;

use crate::errors::NebulaFlowError;
use crate::types::{DataKey, Stream, INSTANCE_BUMP_LIMIT, PERSISTENT_BUMP_LIMIT};

/// Retrieves and auto-increments the global stream identifier counter.
///
/// Maintains a monotonically increasing stream ID generator that guarantees
/// unique identifiers for each new stream. Uses instance storage for high
/// frequency access patterns.
///
/// # Panics
/// Panics if counter overflow is detected (extremely unlikely in practice)
pub fn get_next_stream_id(env: &Env) -> u64 {
    let key = DataKey::GlobalCounter;
    let id: u64 = env
        .storage()
        .instance()
        .get(&key)
        .unwrap_or(0);
    let next_id = id + 1;

    env.storage().instance().set(&key, &next_id);
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_BUMP_LIMIT, INSTANCE_BUMP_LIMIT);

    next_id
}

/// Persists stream state with defensive rent bumping to prevent archival.
///
/// Saves the stream to persistent storage and automatically extends its
/// Time-To-Live window to prevent unexpected ledger archival. This is critical
/// for maintaining active streams across long vesting periods.
///
/// # Arguments
/// * `env` - Soroban environment
/// * `id` - Unique stream identifier
/// * `stream` - Stream data to persist
pub fn save_stream(env: &Env, id: u64, stream: &Stream) {
    let key = DataKey::Stream(id);
    env.storage().persistent().set(&key, stream);
    env.storage()
        .persistent()
        .extend_ttl(&key, PERSISTENT_BUMP_LIMIT, PERSISTENT_BUMP_LIMIT);
}

/// Loads stream state and refreshes storage rent lifetime.
///
/// Retrieves a stream from persistent storage and extends its TTL
/// to ensure continued availability. This pattern prevents races where
/// a stream could be archived mid-read.
///
/// # Arguments
/// * `env` - Soroban environment
/// * `id` - Unique stream identifier
///
/// # Returns
/// Stream data if found, otherwise `StreamNotFound` error
pub fn load_stream(env: &Env, id: u64) -> Result<Stream, NebulaFlowError> {
    let key = DataKey::Stream(id);
    if !env.storage().persistent().has(&key) {
        return Err(NebulaFlowError::StreamNotFound);
    }

    let stream: Stream = env
        .storage()
        .persistent()
        .get(&key)
        .unwrap();
    env.storage()
        .persistent()
        .extend_ttl(&key, PERSISTENT_BUMP_LIMIT, PERSISTENT_BUMP_LIMIT);

    Ok(stream)
}
