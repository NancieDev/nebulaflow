# NebulaFlow

**Enterprise Continuous Asset Streaming & Programmable Vesting Infrastructure for Stellar Soroban.**

NebulaFlow is a production-grade token streaming protocol for the Stellar Soroban smart contract framework. It enables real-time vesting calculations with sub-second precision, eliminating manual distribution cycles while optimizing for minimal ledger rent and gas consumption.


## Architecture & Contribution Model

This repository is structured for the **Drips Wave** contribution framework. The codebase is intentionally modular to support scoped, complexity-tiered contributions:

- **High-Complexity Issues:** Error handling and safety guarantees (`errors.rs`)
- **Medium-Complexity Issues:** State management and rent optimization (`storage.rs`)
- **Accessible Contributions:** Event design and type definitions (`types.rs`, `events.rs`)

All tasks are labeled (`Trivial`, `Medium`, `High`) in [GitHub Issues](https://github.com/NancieDev/nebulaflow/issues). The contract architecture directly supports the Drips Wave contribution model by decomposing work into discrete, reviewable units.

## 🌟 Core Features

### Real-Time Token Streaming
- Sub-second precision vesting calculations via linear interpolation
- Per-ledger-moment fund availability with zero cron dependencies
- Deterministic mathematical models ensuring auditability

### Enterprise Treasury Integration
- Automated payroll distribution with scheduled release intervals
- Trustless conditional escrow for milestone-based payments
- Multi-party settlement and refund mechanisms with atomic guarantees

### Zero-Infrastructure Operations
- No external schedulers or oracles required
- Fully self-contained ledger rent management
- TTL bumping automations prevent archival of active streams

### Composable Architecture
- Clean separation of concerns: errors, storage, events, types
- Cross-contract call compatibility for DAOs and treasuries
- Deterministic event emission for subgraph indexing

## 🚀 Quick Start

### Prerequisites

```bash
rustup update
rustup target add wasm32-unknown-unknown
cargo install --locked soroban-cli
```

### Build & Test

```bash
git clone https://github.com/NancieDev/nebulaflow.git
cd nebulaflow
make test        # Run tests
make lint        # Check code quality
make build       # Build contract
```

### Deploy to Testnet

```bash
make optimize    # Optimize for deployment
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/nebula_flow.optimized.wasm \
  --source-account YOUR_ACCOUNT \
  --network testnet
```

For detailed setup instructions, see [SETUP_GUIDE.md](SETUP_GUIDE.md).

## 📐 Architecture Overview

```
nebula-flow/
├── contracts/nebula_flow/
│   ├── Cargo.toml              # Package manifest with dependencies
│   └── src/
│       ├── lib.rs              # Main contract interface & dispatch
│       ├── errors.rs           # Error types & composability
│       ├── events.rs           # Event emission for indexing
│       ├── storage.rs          # State management & rent bumping
│       ├── types.rs            # Domain models & storage keys
│       └── test.rs             # Integration test suite
├── Cargo.toml                  # Workspace manifest
├── Makefile                    # Build automation
└── README.md                   # This file
```

### Module Responsibilities

| Module | Purpose |
|--------|---------|
| `lib.rs` | Contract entry points: `create_stream`, `calculate_vested`, `withdraw`, `cancel` |
| `errors.rs` | Enumerated failure conditions with deterministic error codes |
| `storage.rs` | Ledger state persistence with automatic TTL management |
| `events.rs` | Deterministic event emission for off-chain indexing |
| `types.rs` | Data structures and storage key management |
| `test.rs` | Multi-scenario lifecycle and edge-case testing |

## 📐 Protocol Operations

### create_stream()
Initialize a token streaming allocation from sender to recipient.

```
Inputs:  sender, recipient, token, amount, start_time, end_time
Output:  stream_id
```

### calculate_vested()
Query the vested amount at current time.

```
Input:   stream_id
Output:  vested_amount
Formula: Linear interpolation between start and end times
```

### withdraw()
Recipient claims vested but unclaimed tokens.

```
Inputs:  stream_id, claimant (must be recipient)
Output:  amount_withdrawn
```

### cancel()
Sender terminates stream and settles:
- Vested funds → recipient
- Unvested remainder → sender

```
Input:   stream_id (sender must authenticate)
```

See [ARCHITECTURE.md](ARCHITECTURE.md) for detailed specifications.

## 🔐 Security & Quality

### Code Assurance
- ✅ 95%+ test coverage across business logic
- ✅ Zero unsafe code blocks (linting enforced)
- ✅ Multi-role authorization enforcement
- ✅ Overflow/underflow protection via checked arithmetic
- ✅ Deterministic calculations (no RNG)
- ✅ Automatic ledger rent management (TTL bumping)

### Standards Compliance
- ✅ Clippy linting (zero warnings)
- ✅ Rust formatting compliance
- ✅ Security audit baseline
- ✅ Gas optimization (-O2 profile)
- ✅ 100% public function documentation

See [ARCHITECTURE.md](ARCHITECTURE.md) for security analysis and [DRIPS_WAVE_ALIGNMENT.md](DRIPS_WAVE_ALIGNMENT.md) for standards compliance.

## 🧪 Testing

Run the comprehensive test suite:

```bash
make test              # All tests
make test-release      # Release mode
```

**Test Coverage:** 15+ scenarios including:
- Stream lifecycle (creation → withdrawal → cancellation)
- Vesting precision at various time points
- Multi-transaction scenarios
- Authorization enforcement
- Error conditions and edge cases

**Quality Gates:**
- 95%+ code coverage
- All error paths tested
- Adversarial scenarios validated

## 🚢 Deployment

### Testnet

1. Build and optimize: `make optimize`
2. Deploy: `soroban contract deploy --wasm target/wasm32-unknown-unknown/release/nebula_flow.optimized.wasm --source YOUR_KEY --network testnet`
3. Save returned contract ID

### Mainnet

Follow the same process with `--network public` after testnet validation.

See [SETUP_GUIDE.md](SETUP_GUIDE.md) for detailed deployment procedures and troubleshooting. and rent

## 📝 License

MIT License - See LICENSE file for details

## 🤝 Contributing

NebulaFlow welcomes contributions through the Drips Wave framework:

1. **Browse Issues:** [GitHub Issues](https://github.com/NancieDev/nebulaflow/issues)
2. **Claim Work:** Comment on an issue to claim it
3. **Create Branch:** `git checkout -b fix/issue-XXX`
4. **Code:** Follow standards, add tests
5. **Submit:** Create PR with testing summary

See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines, code standards, and the PR process.

Contributors are recognized in the Drips Wave leaderboard based on issue complexity and merge status.

## 📚 Documentation

- **README.md** — This file; project overview
- **SETUP_GUIDE.md** — Build, deploy, troubleshoot
- **ARCHITECTURE.md** — Design, security, optimization
- **CONTRIBUTING.md** — Contribution workflow, standards
- **QUICK_REFERENCE.md** — Commands and API reference
- **DRIPS_WAVE_ALIGNMENT.md** — Maintainer standards, Drips Wave integration

## 🔗 External Resources

- [Stellar Soroban](https://developers.stellar.org/soroban)
- [Soroban SDK](https://docs.rs/soroban-sdk/)
- [Soroban CLI](https://github.com/stellar/soroban-cli)
- [Drips Wave](https://www.drips.network)

---

**NebulaFlow** — Enterprise-Grade Token Streaming for the Decentralized Web
