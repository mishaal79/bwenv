//! Logout command - Remove Bitwarden access token from macOS Keychain
//!
//! Securely removes the stored access token, requiring re-authentication
//! for future bwenv operations.

use crate::auth::keychain;
use crate::Result;
use colored::Colorize;

/// Execute the logout command
///
/// # Behavior
/// - Removes access token from macOS Keychain
/// - Displays confirmation message
/// - Success even if no token was stored
///
/// # Returns
/// - `Ok(())` - Token removed successfully or didn't exist
/// - `Err(AppError::KeychainError)` - Keychain deletion failed
pub async fn execute() -> Result<()> {
    // Delete token from keychain
    keychain::delete_token()?;

    println!(
        "\n{} {}",
        "✓".green().bold(),
        "Successfully removed access token from macOS Keychain".green()
    );
    println!(
        "\n{}",
        "You will need to run 'bwenv auth login' to authenticate again".dimmed()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::keychain;

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_logout_success() {
        // Store a test token first
        let test_token = "0.12345678-1234-1234-1234-123456789abc.testdata";
        let store_result = keychain::store_token(test_token);

        // Skip test if keychain is not available (CI environment)
        if store_result.is_err() {
            return;
        }

        // Logout should succeed
        let result = execute().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_logout_when_no_token() {
        // Ensure no token exists
        let _ = keychain::delete_token();

        // Logout should still succeed (idempotent)
        let result = execute().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_logout_idempotent() {
        // Multiple logouts should all succeed
        let result1 = execute().await;
        let result2 = execute().await;
        let result3 = execute().await;

        // All should succeed (or all fail with same keychain error in restricted envs)
        assert!(result1.is_ok());
        assert!(result2.is_ok());
        assert!(result3.is_ok());
    }
}
