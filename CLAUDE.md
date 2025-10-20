# CLAUDE.md - Development Guide for bwenv

This document defines development practices, tooling, and quality gates for the bwenv project. **All contributors (including AI assistants) must follow these guidelines.**

---

## Project Overview

**bwenv** is a secure `.env` file management CLI built with Rust, powered by Bitwarden Secrets Manager SDK.

- **Language**: Rust (edition 2021, MSRV 1.85.0)
- **Target Audience**: Individual developers, small teams (2-10 people)
- **Platform**: macOS (v0.1.0-v0.2.0), Linux support planned
- **Security**: Zero-knowledge encryption, macOS Keychain token storage
- **License**: MIT OR Apache-2.0

---

## Development Philosophy

### Linus Torvalds Principles

1. **"Good Taste" - Eliminate Special Cases**
   - Break problems to atomic level
   - Use systemic thinking and root cause analysis
   - Eliminate edge cases instead of adding conditionals
   - Example: Keychain-first auth eliminates "plaintext env var" special case

2. **"Never Break Userspace"**
   - Any change breaking existing programs is a bug
   - Backward compatibility is sacred
   - Example: Environment variable auth still works in CI/CD

3. **Simplicity Obsession**
   - Follow DRY (Don't Repeat Yourself)
   - Use YAGNI (You Aren't Gonna Need It)
   - Semantic naming for code artifacts
   - Clear data structures over complex algorithms

### Code Quality Standards

- **No "enhanced" language** - Be precise (improved, optimized, refactored)
- **Evidence-based decisions** - Validate assumptions with documentation/tests
- **Call out assumptions** - Document what we're assuming
- **Think in systems** - How changes interact with dependencies

---

## Tooling & Infrastructure

### Required Tools

```bash
# Core Rust toolchain
rustup component add rustfmt clippy

# Security & audit tools
cargo install cargo-audit
cargo install cargo-deny

# Release management
cargo install git-cliff
cargo install cargo-release-plz

# Optional (recommended)
cargo install cargo-outdated
cargo install cargo-machete
```

### Project-Specific Tools

- **keyring** (v3.6): macOS Keychain integration
- **rpassword** (v7.3): Secure password input
- **bitwarden** (v1.0): Official Bitwarden Rust SDK

---

## Quality Gates (ALL MUST PASS)

### 1. Code Formatting

```bash
cargo fmt --all
```

**Enforcement:** Pre-commit hook automatically runs `cargo fmt`

**Standard:** Official Rust formatting (rustfmt.toml if customized)

---

### 2. Linting (Clippy)

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

**Configuration:** `clippy.toml`
- Cognitive complexity: ≤15
- Max function parameters: ≤7
- Type complexity: ≤250

**Enforcement:** Zero warnings policy in CI/CD

---

### 3. Testing

```bash
# Unit + integration tests
cargo test --lib

# All tests (including E2E)
cargo test

# Keychain integration tests (manual authorization required)
cargo test --lib -- --ignored
```

**Coverage Requirements:**
- Unit tests for all public APIs
- Integration tests for CLI commands
- Property-based tests for parsers
- E2E tests for Bitwarden integration

**Current Status:** 94 passing tests, 11 keychain tests (require manual auth)

---

### 4. Build Verification

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

**Release Profile:**
- Optimization: Level 3 (opt-level = 3)
- LTO: Enabled (thin LTO for faster builds)
- Codegen units: 1 (maximum optimization)
- Strip: Enabled (smaller binaries)

---

### 5. Security Audit

```bash
# Check for known vulnerabilities
cargo audit
```

**Known Issues (Documented):**
- RUSTSEC-2023-0071: RSA Marvin Attack (upstream Bitwarden SDK)
- RUSTSEC-2024-0421: idna Punycode (low risk for bwenv)
- RUSTSEC-2024-0370: proc-macro-error unmaintained (build-time only)

**Policy:** Document upstream issues in `deny.toml`, never ignore our own code issues

---

### 6. License & Dependency Compliance

```bash
# Check licenses, advisories, bans, sources
cargo deny check
```

**Configuration:** `deny.toml`

**Allowed Licenses:**
- MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause
- ISC, Unicode-DFS-2016, CC0-1.0, 0BSD, Zlib, MPL-2.0

**Exceptions:** Bitwarden SDK crates (GPL-3.0, executable not library)

---

## Git Workflow

### Conventional Commits

**Format:**
```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `perf`: Performance improvement
- `refactor`: Code restructuring (no behavior change)
- `test`: Adding/updating tests
- `chore`: Build/tooling changes
- `security`: Security improvements

**Examples:**
```bash
feat(auth): Add macOS Keychain authentication
fix(parser): Handle multiline .env values correctly
docs(readme): Update authentication quickstart
perf(cache): Optimize token retrieval from keychain
```

### Branch Naming

- `feature/` - New features (e.g., `feature/keychain-auth`)
- `fix/` - Bug fixes (e.g., `fix/env-parser-crash`)
- `docs/` - Documentation (e.g., `docs/update-readme`)
- `chore/` - Maintenance (e.g., `chore/update-deps`)

### Commit Process

```bash
# 1. Make changes
# 2. Run quality gates
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release

# 3. Stage changes
git add .

# 4. Commit (pre-commit hook runs fmt + clippy)
git commit -m "feat(auth): Add token rotation command"

# 5. Push
git push
```

**Pre-commit Hook:** Automatically runs `cargo fmt` and `cargo clippy`

---

## Release Process

### Versioning (SemVer)

- **MAJOR**: Breaking changes (e.g., 1.0.0 → 2.0.0)
- **MINOR**: New features, backward-compatible (e.g., 0.1.0 → 0.2.0)
- **PATCH**: Bug fixes, backward-compatible (e.g., 0.1.0 → 0.1.1)

### Changelog Generation

```bash
# Generate unreleased changes
git cliff --unreleased --tag v0.2.0

# Update CHANGELOG.md
git cliff --output CHANGELOG.md
```

**Configuration:** `cliff.toml` (conventional commits format)

### Release Checklist

- [ ] All quality gates pass
- [ ] Version bumped in `Cargo.toml`
- [ ] CHANGELOG.md updated with `git cliff`
- [ ] README.md reflects new features
- [ ] E2E tests pass
- [ ] Tag release: `git tag v0.2.0`
- [ ] Push: `git push && git push --tags`
- [ ] GitHub Actions builds and publishes release

---

## Process Leak Prevention

### Problem
Tests that spawn processes (E2E tests running CLI binary) can leave phantom processes when interrupted (Ctrl+C) or panicking.

### Solution
The `TestContext` Drop trait automatically kills spawned processes:

```rust
impl Drop for TestContext {
    fn drop(&mut self) {
        // Kill bwenv processes spawned by this test
        let _ = std::process::Command::new("pkill")
            .args(&["-9", "-f", &format!("bwenv.*{}", self.project_name)])
            .status();
    }
}
```

### Prevention Tools

**Pre-test Cleanup Script:**
```bash
# Check for leaked processes
./scripts/check-process-leaks.sh

# Auto-cleanup before tests
./scripts/check-process-leaks.sh --cleanup
```

**Cargo Aliases:**
```bash
# Run tests with automatic cleanup
cargo test-clean

# Run tests and verify no leaks
cargo test-watch
```

**Clippy Lints:** See `clippy.toml` for process management lint configuration

**Full Guide:** See `docs/TESTING.md` for comprehensive testing patterns and troubleshooting

---

## Testing Strategy

### Unit Tests

**Location:** `#[cfg(test)] mod tests` in source files

**Coverage:**
- All public functions
- Error handling paths
- Edge cases (empty input, invalid format, etc.)
- Token validation regex patterns

**Interactive Tests**: Tests requiring macOS Keychain authorization are marked `#[ignore]` to prevent CI/CD hangs. Run manually with: `cargo test --lib -- --ignored`

**Example:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_token_format_valid() {
        let token = "0.abc12345-1234-1234-1234-123456789abc.token_data";
        assert!(validate_token_format(token).is_ok());
    }

    #[test]
    fn test_validate_token_format_invalid() {
        assert!(validate_token_format("invalid").is_err());
    }
}
```

### Integration Tests

**Location:** `tests/integration/`

**Scope:** CLI command parsing, argument validation, error messages

**Run:** `cargo test --test integration_tests`

### E2E Tests

**Location:** `tests/e2e/`

**Scope:** Real Bitwarden Secrets Manager integration

**Setup:**
```bash
# 1. Create .env.test
cp .env.test.example .env.test

# 2. Add Bitwarden token
echo "BITWARDEN_ACCESS_TOKEN=your_token" >> .env.test

# 3. Run E2E tests
./scripts/run-e2e-tests.sh
```

**Note:** E2E tests require real Bitwarden account + access token

### Keychain Integration Tests

**Location:** `src/auth/keychain.rs` (marked `#[ignore]`)

**Why Ignored:** Require macOS Keychain user authorization prompt

**Run Manually:**
```bash
cargo test --lib -- --ignored
# Click "Always Allow" when prompted by macOS
```

---

## Security Best Practices

### Token Handling

- ❌ **NEVER log tokens** (not even in debug/trace mode)
- ❌ **NEVER echo tokens** in terminal (use `rpassword`)
- ❌ **NEVER include tokens in error messages**
- ✅ **Always validate format** before storage
- ✅ **Use keychain storage** for local development
- ✅ **Use env vars only in CI/CD** (auto-detected)

### Code Review Checklist

- [ ] No token logging (`log::debug!`, `println!`, etc.)
- [ ] Secure input for passwords (`rpassword::prompt_password`)
- [ ] Token validation before storage
- [ ] Error messages don't leak sensitive data
- [ ] Tests don't commit real tokens

### Security Audit Workflow

```bash
# 1. Check for vulnerabilities
cargo audit

# 2. Review findings
# - Our code issues: FIX IMMEDIATELY
# - Upstream issues: Document in deny.toml

# 3. Run cargo-deny
cargo deny check

# 4. Document any exceptions
# Edit deny.toml with rationale
```

---

## CI/CD Pipelines

### GitHub Actions Workflows

**`.github/workflows/ci.yml`**
- Runs on: Push to any branch
- Jobs: fmt, clippy, test, build
- Quality gates enforced

**`.github/workflows/test-enhanced.yml`**
- Runs on: Pull requests
- Extended test coverage
- E2E tests (with secrets)

**`.github/workflows/release.yml`**
- Runs on: Tag push (`v*`)
- Builds multi-platform binaries
- Publishes to GitHub Releases
- Uploads to crates.io (if configured)

**`.github/workflows/release-plz.yml`**
- Automated release PR creation
- Changelog generation
- Version bumping

---

## Documentation Standards

### Code Documentation

```rust
/// Stores a Bitwarden access token in macOS Keychain.
///
/// # Arguments
/// * `token` - Bitwarden access token (format: `0.{uuid}.{data}`)
///
/// # Returns
/// * `Ok(())` if token stored successfully
/// * `Err(AppError::KeychainError)` if keychain access fails
/// * `Err(AppError::InvalidTokenFormat)` if token format invalid
///
/// # Security
/// Token is encrypted (AES-256) and stored in user's login keychain.
/// Service: `com.bwenv.bitwarden`, Account: `default`
///
/// # Example
/// ```rust
/// use bwenv::auth::keychain;
///
/// keychain::store_token("0.abc123-...).unwrap();
/// ```
pub fn store_token(token: &str) -> Result<()> {
    // Implementation
}
```

### README.md Structure

1. Project overview + badges
2. Why bwenv? (value proposition)
3. Features
4. Prerequisites
5. Installation
6. Quick Start (5-minute guide)
7. Commands (detailed reference)
8. Authentication
9. Troubleshooting
10. Contributing
11. License

---

## Common Tasks

### Add New Command

1. Create `src/commands/<command>/mod.rs`
2. Implement command logic
3. Add to `src/cli/mod.rs` enum
4. Write unit tests
5. Update README.md
6. Add E2E test if needed

### Add New Dependency

```bash
# 1. Add to Cargo.toml
cargo add <crate>

# 2. Update deny.toml if license check fails
# Edit deny.toml → [licenses]

# 3. Run audit
cargo audit
cargo deny check

# 4. Document in CLAUDE.md if new security consideration
```

### Update Bitwarden SDK

```bash
# 1. Update version
cargo update -p bitwarden

# 2. Run tests
cargo test

# 3. Check for new vulnerabilities
cargo audit

# 4. Update deny.toml if new issues found
```

---

## Troubleshooting Development Issues

### Tests Hanging (Keychain)

**Problem:** Tests hang waiting for keychain authorization

**Solution:**
```bash
# Skip keychain tests in CI
cargo test --lib

# Run keychain tests manually
cargo test --lib -- --ignored
```

### Clippy Warnings

**Problem:** `cargo clippy` shows warnings

**Solution:**
```bash
# Auto-fix simple issues
cargo clippy --fix

# Review remaining warnings
cargo clippy --all-targets -- -D warnings
```

### Build Failures (Missing Dependencies)

**Problem:** Missing `keyring` or `rpassword`

**Solution:**
```bash
# Ensure dependencies installed
cargo build

# Check Cargo.lock exists
ls -la Cargo.lock

# If missing, regenerate
cargo update
```

---

## Contact & Support

- **Issues:** https://github.com/yourusername/bwenv/issues
- **Discussions:** https://github.com/yourusername/bwenv/discussions
- **Security:** Report privately to security@yourdomain.com

---

## Changelog

- **2025-01-19**: Added macOS Keychain authentication (v0.2.0)
- **2024-10-17**: Initial release with Bitwarden SDK integration (v0.1.0)

---

**Remember:** Good code is simple, tested, and never breaks userspace. When in doubt, ask "Is there a simpler way?"
