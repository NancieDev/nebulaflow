# NebulaFlow Architecture

## 🏗️ Design Philosophy

NebulaFlow is built on several core architectural principles:

### 1. **Separation of Concerns**
Each module has a single, well-defined responsibility:
- **lib.rs:** Contract public interface and business logic
- **errors.rs:** Error types for composable contracts
- **storage.rs:** Ledger state persistence and TTL management
- **events.rs:** Event emission for off-chain indexing
- **types.rs:** Domain models and storage keys

### 2. **Determinism**
All operations are deterministic and mathematically predictable:
- Linear interpolation for vesting calculations
- No floating-point arithmetic (128-bit integers only)
- Explicit error handling for all failure modes

### 3. **Composability**
Designed for seamless integration with other smart contracts:
- Clean error propagation
- Standard token interface compliance
- Deterministic event emission

### 4. **Security**
Multiple layers of protection:
- Authorization checks on all state-modifying operations
- Overflow/underflow detection via checked arithmetic
- No unsafe code blocks allowed
- Ledger rent protection via automatic TTL bumping

## 📐 Module Architecture

### lib.rs - Contract Interface

```
NebulaFlowContract
├── create_stream()
│   ├── Validation
│   ├── Token transfer (escrow)
│   ├── Stream state creation
│   └── Event emission
├── calculate_vested()
│   └── Linear interpolation
├── withdraw()
│   ├── Authorization check
│   ├── Vesting calculation
│   ├── State update
│   ├── Token transfer
│   └── Event emission
└── cancel()
    ├── Authorization check
    ├── Settlement calculation
    ├── State termination
    ├── Dual token transfers
    └── Event emission
```

### errors.rs - Error Enumeration

Nine explicit error states with deterministic codes:

| Code | Error | Implication |
|------|-------|-------------|
| 1 | InvalidAmount | Validation failure |
| 2 | InvalidTimeframe | Validation failure |
| 3 | StartTimeInPast | Validation failure |
| 4 | StreamNotFound | State not found |
| 5 | Unauthorized | Authorization failure |
| 6 | StreamAlreadyCancelled | State conflict |
| 7 | StreamNotStarted | Temporal constraint |
| 8 | ZeroWithdrawableBalance | Business logic |
| 9 | MathOverflow | Arithmetic failure |

### storage.rs - State Management

Three core functions for ledger operations:

```rust
get_next_stream_id()    // Monotonic counter with TTL bump
save_stream()           // Persist state with TTL extension
load_stream()           // Retrieve with TTL refresh
```

**Rent Management:**
- Instance storage: 30-day rolling window (counters, short-lived state)
- Persistent storage: 90-day rolling window (active stream records)

### events.rs - Event Emission

Three deterministic event types:

```rust
emit_stream_created()   // Parameters: sender, recipient, token, amount
emit_withdrawal()       // Parameters: claimant, amount
emit_cancellation()     // Parameters: refunded, vested_payout
```

**Subgraph Indexing:**
- Deterministic topic structure enables off-chain aggregation
- All events include sufficient context for state reconstruction

### types.rs - Data Models

**Stream Struct:**
```rust
pub struct Stream {
    sender: Address,           // Stream originator
    recipient: Address,        // Token beneficiary
    token: Address,            // Stellar asset contract
    total_amount: i128,        // Total allocation
    start_time: u64,           // Vesting start (Unix timestamp)
    end_time: u64,             // Vesting completion (Unix timestamp)
    withdrawn_amount: i128,    // Cumulative withdrawals
    is_cancelled: bool,        // Termination flag
}
```

**Storage Keys:**
```rust
pub enum DataKey {
    GlobalCounter,             // u64 counter
    Stream(u64),               // Stream-specific storage
}
```

## 🔄 Operation Flow

### Create Stream

```
User Request
    ↓
[Validation]
    • Amount > 0
    • Start < End
    • Start > Current Time
    ↓
[Token Escrow]
    • Transfer from sender → contract
    ↓
[Stream Initialization]
    • Generate unique ID
    • Create Stream struct
    • Persist to storage
    • Extend TTL (90 days)
    ↓
[Event Emission]
    • Emit stream_created event
    ↓
Return Stream ID
```

### Calculate Vested

```
Stream Query
    ↓
[Time Check]
    • If current ≤ start: return 0
    • If current ≥ end: return total
    ↓
[Linear Interpolation]
    elapsed = current - start
    duration = end - start
    vested = (elapsed / duration) * total
    ↓
Return Vested Amount
```

### Withdraw

```
Withdrawal Request
    ↓
[Authorization]
    • Verify claimant = recipient
    ↓
[State Validation]
    • Stream exists
    • Not cancelled
    • Time > start_time
    ↓
[Calculate Withdrawable]
    total_vested = calculate_vested()
    withdrawable = total_vested - withdrawn_amount
    ↓
[Transfer & Update]
    • Update withdrawn_amount
    • Persist state with TTL bump
    • Transfer to recipient
    ↓
[Event Emission]
    • Emit withdrawal event
    ↓
Return Amount Withdrawn
```

### Cancel

```
Cancellation Request
    ↓
[Authorization]
    • Verify caller = sender
    ↓
[State Validation]
    • Stream exists
    • Not already cancelled
    ↓
[Calculate Settlement]
    total_vested = calculate_vested()
    unwithdrawn_vested = total_vested - withdrawn_amount
    refund_amount = total_amount - total_vested
    ↓
[Dual Settlement]
    • Transfer unwithdrawn_vested → recipient
    • Transfer refund_amount → sender
    ↓
[State Termination]
    • Mark is_cancelled = true
    • Update withdrawn_amount = total_vested
    • Persist state
    ↓
[Event Emission]
    • Emit cancellation event
    ↓
Complete
```

## 💾 Storage Layout

### Instance Storage (High-Frequency Access)
```
DataKey::GlobalCounter → u64 (stream ID counter)
```

### Persistent Storage (Stream Records)
```
DataKey::Stream(ID) → Stream {
    sender: Address
    recipient: Address
    token: Address
    total_amount: i128
    start_time: u64
    end_time: u64
    withdrawn_amount: i128
    is_cancelled: bool
}
```

## ⛽ Gas Optimization Considerations

### Per-Operation Cost Analysis

| Operation | Primary Cost | Optimization |
|-----------|-------------|-------------|
| create_stream | Token transfer | Single escrow transfer |
| calculate_vested | Arithmetic | 128-bit wide integers, no floats |
| withdraw | Token transfer + state update | TTL bump amortized over 90 days |
| cancel | Dual transfers + state update | Conditional transfers (skip if 0) |

### Ledger Rent Efficiency

- **Amortized TTL Bumping:** Cost spreads across multiple transactions
- **Conditional Transfers:** Zero-amount transfers skipped
- **Monotonic Counter:** Single instance key (no per-stream overhead)

## 🔐 Security Analysis

### Authorization Model

- **Public Entry Points:** Require cryptographic signatures
- **Caller Verification:** `require_auth()` on state-modifying operations
- **Role Enforcement:** Distinct sender, recipient, and caller identities

### Arithmetic Safety

- **Checked Operations:** All arithmetic uses `checked_*` methods
- **Wide Integer Math:** 128-bit intermediate calculations prevent overflow
- **Deterministic Rounding:** Integer division in one direction only

### State Invariants

**Maintained Invariants:**
```
withdrawn_amount ≤ total_amount              // No over-withdrawal
total_vested ≤ total_amount                  // Vesting doesn't exceed allocation
start_time < end_time                        // Time ordering
if is_cancelled then withdrawn_amount = total_vested // Post-cancellation state
```

## 🧪 Testing Strategy

### Test Categories

1. **Lifecycle Tests:** Full stream creation → cancellation
2. **Precision Tests:** Vesting calculation at various time points
3. **Authorization Tests:** Unauthorized caller rejection
4. **Edge Cases:** Boundary conditions, timing quirks
5. **Error Scenarios:** Invalid inputs, precondition violations

### Property-Based Guarantees

- **Determinism:** Same inputs always produce same outputs
- **Fund Safety:** Total transferred never exceeds allocated
- **Temporal Monotonicity:** Vesting increases monotonically with time
- **Authorization Enforcement:** Only authorized parties can withdraw/cancel

## 📈 Scalability Considerations

### Per-Stream Storage
- Single `Stream` struct entry per stream
- O(1) lookup via stream ID
- No index scanning required

### Throughput
- Parallel stream creation supported
- Independent stream operations (no global locks)
- TTL bumping amortized across multiple transactions

### State Growth
- Linear with number of active streams
- Old, cancelled streams remain in state (archival possible)
- No unbounded growth vectors identified

## 🔮 Future Architecture Considerations

### Potential Enhancements

1. **Stream Updates:** Modify allocation mid-stream (requires governance)
2. **Batch Operations:** Multiple streams in single transaction
3. **Advanced Vesting:** Non-linear vesting curves (requires new calculation)
4. **Stream Delegation:** Recipient transfer capabilities
5. **Cross-Contract Composability:** DAO treasury integration

---

**NebulaFlow** — Mathematically Precise, Composably Secure, Operationally Efficient
