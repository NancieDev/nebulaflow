# Contributing to NebulaFlow

Thank you for your interest in contributing to NebulaFlow! This document provides guidelines and instructions for participating in the project.

## 🎯 Contribution Guidelines

### Code Quality Standards

- **Rust Style:** Follow official Rust conventions and idiomatic patterns
- **Documentation:** All public functions must have doc comments with examples
- **Testing:** New features require corresponding test coverage
- **Linting:** Code must pass `cargo clippy` without warnings
- **Formatting:** Code must be formatted with `cargo fmt`

### Before You Start

1. **Search existing issues** to avoid duplicate work
2. **Check the roadmap** to understand planned features
3. **Open an issue** for substantial changes to discuss approach
4. **Use feature branches** for your work

### Getting Started

```bash
# Clone the repository
git clone https://github.com/NancieDev/nebulaflow.git
cd nebulaflow

# Install Rust toolchain (if needed)
rustup update
rustup target add wasm32-unknown-unknown

# Install development dependencies
cargo build
cargo test

# Run code quality checks
make lint fmt-check
```

## 📋 Drips Wave Integration

NebulaFlow participates in the Drips Wave Sprints Framework. Issues are labeled with complexity:

- **Trivial:** Small fixes, documentation, or straightforward enhancements (1-3 points)
- **Medium:** Feature implementations, moderate refactoring (5-8 points)
- **High:** Complex architectural changes, security concerns (13+ points)

### Submitting Work

1. **Pick an issue** from GitHub with appropriate difficulty
2. **Comment** on the issue to claim it
3. **Create a feature branch** from the issue number: `git checkout -b fix/issue-123`
4. **Work on the fix** following the code quality standards
5. **Write tests** for your changes
6. **Submit a pull request** with a clear description

## 🔄 Pull Request Process

### Before Submitting

- [ ] Tests pass: `make test`
- [ ] Code is formatted: `make fmt`
- [ ] Linting passes: `make lint`
- [ ] Security audit passes: `make audit`
- [ ] Documentation is updated
- [ ] Commit messages are clear and descriptive

### PR Description Template

```markdown
## Description
Brief description of changes

## Related Issue
Closes #XXX

## Changes
- Change 1
- Change 2
- Change 3

## Testing
Describe testing performed

## Checklist
- [ ] Tests added/updated
- [ ] Documentation updated
- [ ] No breaking changes
```

### Review Process

1. **Automated checks** must pass (CI/CD pipeline)
2. **Code review** by maintainers
3. **Approval** before merge
4. **Squash merge** to main branch

## 🔍 Code Review Standards

### What We Look For

**Correctness:**
- Logic is sound and handles edge cases
- Error handling is appropriate
- No unsafe code without justification

**Performance:**
- No unnecessary allocations
- Efficient data structures
- Minimal gas consumption for contract operations

**Readability:**
- Clear variable and function names
- Appropriate comments for complex logic
- Follows project conventions

**Security:**
- No known vulnerabilities introduced
- Input validation where needed
- Proper authorization checks

## 📚 Documentation

### Adding Documentation

- **Doc comments:** Use `///` for public items
- **Examples:** Include example code in doc comments
- **README updates:** Update README.md for user-facing changes
- **Architecture notes:** Document major design decisions in ADRs

### Example Documentation

```rust
/// Calculates the vested amount for a stream at the current time.
///
/// Uses linear interpolation to determine how much has been vested
/// between the start and end timestamps.
///
/// # Arguments
/// * `stream_id` - Unique stream identifier
///
/// # Returns
/// Amount vested in base units
///
/// # Errors
/// Returns `StreamNotFound` if the stream doesn't exist
///
/// # Example
/// ```
/// let vested = contract.calculate_vested(stream_id)?;
/// ```
pub fn calculate_vested(env: Env, stream_id: u64) -> Result<i128, NebulaFlowError> {
    // implementation
}
```

## 🐛 Reporting Bugs

### Bug Report Guidelines

- **Clear title:** Use format `[BUG] Brief description`
- **Reproduction steps:** Step-by-step instructions
- **Expected vs actual:** Clear distinction between expected and observed behavior
- **Environment:** Rust version, OS, Soroban CLI version
- **Logs:** Include relevant error messages or logs

## ⚠️ Code of Conduct

All contributors are expected to:

- **Be respectful** to other contributors
- **Provide constructive feedback** during reviews
- **Collaborate openly** on technical decisions
- **Respect the project's goals** and values
- **Refrain from harassment** or discriminatory behavior

## 📖 Resources

- **Stellar Docs:** https://developers.stellar.org/soroban
- **Soroban SDK:** https://docs.rs/soroban-sdk
- **Soroban CLI:** https://github.com/stellar/soroban-cli
- **Repository:** https://github.com/NancieDev/nebulaflow
- **Testnet Faucet:** https://laboratory.stellar.org/#account-creator
- **Block Explorer:** https://stellar.expert/explorer/

## 🎖️ Recognition

Contributors are recognized through:

- **GitHub Commit History:** Your contributions are permanently recorded
- **Drips Wave Leaderboard:** Points awarded based on issue complexity
- **Contributor List:** Featured in project documentation
- **Rewards:** Eligible for Drips Wave rewards program

## 📜 License

By contributing, you agree that your contributions will be licensed under the MIT License.

---

Thank you for contributing to NebulaFlow! Your work helps build enterprise-grade infrastructure for token streaming on Stellar Soroban.
