use soroban_sdk::contracterror;

/// Protocol error types with explicit transactional fail-states.
///
/// These errors are designed for deterministic, composable cross-contract interactions.
/// Each error is assigned a unique code for programmatic error handling.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum NebulaFlowError {
    /// Allocation amount must be greater than zero.
    InvalidAmount = 1,

    /// Stream duration or start/end timestamp parameters are invalid.
    InvalidTimeframe = 2,

    /// Start timestamp cannot be scheduled in the past.
    StartTimeInPast = 3,

    /// The specified stream identifier does not exist in ledger storage.
    StreamNotFound = 4,

    /// Caller is not authorized to perform this operation.
    Unauthorized = 5,

    /// The stream schedule has already been terminated.
    StreamAlreadyCancelled = 6,

    /// Stream vesting period has not yet commenced.
    StreamNotStarted = 7,

    /// No liquid funds are currently available for withdrawal.
    ZeroWithdrawableBalance = 8,

    /// Arithmetic bounds exceeded during linear interpolation.
    MathOverflow = 9,
}
