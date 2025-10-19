# Testing Guide for bwenv

## Process Leak Prevention

### Problem
When tests spawn processes (E2E tests that run the CLI binary), interrupted tests (Ctrl+C) can leave phantom processes running.

### Solution
The `TestContext` Drop trait automatically kills spawned processes on cleanup:

```rust
impl Drop for TestContext {
    fn drop(&mut self) {
        // Kills bwenv processes spawned by this test
        let _ = std::process::Command::new("pkill")
            .args(&["-9", "-f", &format!("bwenv.*{}", self.project_name)])
            .status();
    }
}
```

### Best Practices

#### 1. **Always Use TestContext for Process Spawning**
```rust
// ✅ GOOD: Spawned via TestContext helper (automatic cleanup)
let output = run_bwenv(&ctx, &["list"])?;

// ❌ BAD: Direct Command::new() without cleanup
let output = Command::new("bwenv").arg("list").output()?;
```

#### 2. **Check for Process Leaks Before Tests**
```bash
# Manual check
./scripts/check-process-leaks.sh

# Auto-cleanup before tests
./scripts/check-process-leaks.sh --cleanup
cargo test

# Or use alias
cargo test-clean
```

#### 3. **Monitor Process Leaks After Tests**
```bash
# Run tests and check for leaks
cargo test-watch

# Or manually
cargo test
ps aux | grep bwenv | grep -v grep
```

## Linting for Process Safety

### Clippy Rules
The following clippy lints help prevent process leaks:

- `missing_panics_doc`: Forces documentation of panic paths
- `undocumented_unsafe_blocks`: Requires unsafe code documentation
- `unused_io_amount`: Catches ignored I/O results

```bash
# Run with strict linting
cargo clippy --all-targets -- -D warnings
```

### Manual Code Review Checklist

When adding code that spawns processes, verify:

- [ ] Process is spawned via TestContext or similar RAII wrapper
- [ ] Drop trait implemented for cleanup if creating new test context
- [ ] Signal handlers registered if long-running process
- [ ] CI/CD cleanup steps added if background processes used

## Common Patterns

### Pattern 1: Test Context RAII (Recommended)
```rust
pub struct TestContext {
    spawned_process: Option<Child>,
}

impl Drop for TestContext {
    fn drop(&mut self) {
        if let Some(mut child) = self.spawned_process.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
```

### Pattern 2: Explicit Cleanup Guard
```rust
struct ProcessGuard(Child);

impl Drop for ProcessGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

let guard = ProcessGuard(Command::new("bwenv").spawn()?);
// Automatic cleanup on scope exit
```

### Pattern 3: Signal Handlers (Production Code)
```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

let running = Arc::new(AtomicBool::new(true));
let r = running.clone();

ctrlc::set_handler(move || {
    r.store(false, Ordering::SeqCst);
})?;

while running.load(Ordering::SeqCst) {
    // Process work
}
```

## CI/CD Integration

### GitHub Actions Example
```yaml
- name: Check for process leaks
  run: ./scripts/check-process-leaks.sh --cleanup

- name: Run tests
  run: cargo test

- name: Verify no leaked processes
  run: ./scripts/check-process-leaks.sh
```

## Troubleshooting

### Issue: Tests hang indefinitely
**Cause**: Child process not terminating
**Fix**: Add timeout to Command::wait_with_output()

```rust
use std::time::Duration;

let output = tokio::time::timeout(
    Duration::from_secs(30),
    async { command.wait_with_output().await }
).await??;
```

### Issue: "Resource busy" errors in tests
**Cause**: Previous test leaked process holding resources
**Fix**: Run cleanup script before tests

```bash
./scripts/check-process-leaks.sh --cleanup
cargo test
```

### Issue: Phantom processes after Ctrl+C
**Cause**: Drop trait not implemented or not triggered
**Fix**: Ensure TestContext Drop is called (use explicit cleanup() if needed)

## References

- Rust Process Management: https://doc.rust-lang.org/std/process/
- RAII Pattern: https://en.wikipedia.org/wiki/Resource_acquisition_is_initialization
- Clippy Lints: https://rust-lang.github.io/rust-clippy/
