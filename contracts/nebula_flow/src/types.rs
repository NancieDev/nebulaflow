use soroban_sdk::{Address, Bytes, Env};

/// Stream data structure persisted in ledger storage.
///
/// Represents a single token streaming allocation with linear vesting mechanics.
#[derive(Clone, Debug)]
pub struct Stream {
    /// Address that funded the stream
    pub sender: Address,

    /// Address receiving the vested tokens
    pub recipient: Address,

    /// Stellar asset contract address for token transfers
    pub token: Address,

    /// Total amount of tokens to stream (in base units)
    pub total_amount: i128,

    /// Unix timestamp when vesting begins
    pub start_time: u64,

    /// Unix timestamp when vesting completes
    pub end_time: u64,

    /// Cumulative amount already withdrawn
    pub withdrawn_amount: i128,

    /// Whether stream has been terminated
    pub is_cancelled: bool,
}

/// Ledger storage key enumeration.
///
/// Maps logical data entities to deterministic storage keys for persistence.
#[derive(Clone, Debug)]
pub enum DataKey {
    /// Global counter for stream ID generation
    GlobalCounter,

    /// Individual stream state keyed by stream_id
    Stream(u64),
}

// State Rent Scaling Constants
// Based on 5-second average ledger close times

/// Ledgers per day = 86400 seconds / 5 seconds = 17,280
pub const DAY_IN_LEDGERS: u32 = 17_280;

/// Instance state TTL: 30 days (rolling window)
/// Instance storage holds the global counter and short-lived operational state
pub const INSTANCE_BUMP_LIMIT: u32 = DAY_IN_LEDGERS * 30;

/// Persistent storage TTL: 90 days (rolling window for active streams)
/// Persistent storage holds individual stream records
pub const PERSISTENT_BUMP_LIMIT: u32 = DAY_IN_LEDGERS * 90;

impl DataKey {
    /// Serializes the data key to a ledger-compatible byte representation.
    pub fn as_bytes(&self, env: &Env) -> Bytes {
        match self {
            DataKey::GlobalCounter => Bytes::from_slice(env, b"global_counter"),
            DataKey::Stream(id) => {
                let mut buf = vec![env, 0u8; 9];
                buf.set(0, 1u8);
                let id_bytes = id.to_le_bytes();
                for (i, byte) in id_bytes.iter().enumerate() {
                    buf.set((i + 1) as u32, *byte);
                }
                buf
            }
        }
    }
}
