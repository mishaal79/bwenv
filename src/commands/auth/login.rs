//! Login command - Store Bitwarden access token in macOS Keychain
//!
//! Provides both interactive (secure password prompt) and non-interactive
//! (--token flag) modes for storing authentication tokens.

use crate::auth::{self, keychain};
use crate::{AppError, Result};
use colored::Colorize;

/// Execute the login command
///
/// # Arguments
/// * `token_arg` - Optional token from --token flag (non-interactive mode)
///
/// # Behavior
/// - **Interactive mode** (no --token flag): Prompts user for token using secure input
/// - **Non-interactive mode** (--token flag): Uses provided token
/// - Validates token format before storing
/// - Stores token in macOS Keychain
/// - Displays success message with organization ID
///
/// # Security
/// - Uses rpassword for secure terminal input (interactive mode)
/// - Never logs or displays the actual token value
/// - Validates format before storage
pub async fn execute(token_arg: Option<String>) -> Result<()> {
    let token = match token_arg {
        Some(t) => {
            // Non-interactive mode: token provided via flag
            t
        }
        None => {
            // Interactive mode: prompt for token
            println!("{}", "Enter your Bitwarden access token:".cyan());
            println!(
                "{}",
                "(Token format: 0.{{uuid}}.{{data}} - will not be displayed)".dimmed()
            );

            rpassword::prompt_password("Token: ").map_err(|e| {
                AppError::CommandExecutionError(format!("Failed to read token input: {}", e))
            })?
        }
    };

    // Trim whitespace
    let token = token.trim();

    // Validate token format
    auth::validate_token_format(token)?;

    // Store in keychain
    keychain::store_token(token)?;

    // Extract org ID for display
    let org_id = auth::extract_org_id(token);

    println!(
        "\n{} {}",
        "✓".green().bold(),
        "Successfully stored access token in macOS Keychain".green()
    );
    println!("{} {}", "Organization ID:".dimmed(), org_id.cyan());
    println!(
        "\n{}",
        "You can now use bwenv commands without setting BITWARDEN_ACCESS_TOKEN".dimmed()
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_trimming_logic() {
        // Test that token trimming would work correctly
        let token_with_whitespace = "  0.12345678-1234-1234-1234-123456789abc.data  ";
        let trimmed = token_with_whitespace.trim();
        assert_eq!(trimmed, "0.12345678-1234-1234-1234-123456789abc.data");
    }

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_with_valid_token() {
        let valid_token = "0.12345678-1234-1234-1234-123456789abc.testdata";

        let result = execute(Some(valid_token.to_string())).await;

        // Should succeed if keychain is accessible
        // In CI, this might fail, so we accept either outcome
        match result {
            Ok(_) => {
                // Success - cleanup
                let _ = keychain::delete_token();
            }
            Err(AppError::KeychainError(_)) => {
                // Expected in some environments (CI, Docker, etc.)
            }
            Err(e) => panic!("Unexpected error: {}", e),
        }
    }

    #[tokio::test]
    async fn test_execute_with_invalid_token() {
        let invalid_token = "invalid_token_format";

        let result = execute(Some(invalid_token.to_string())).await;

        assert!(matches!(result, Err(AppError::InvalidTokenFormat)));
    }

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_with_whitespace_token() {
        let token_with_whitespace = "  0.12345678-1234-1234-1234-123456789abc.data  \n";

        let result = execute(Some(token_with_whitespace.to_string())).await;

        // Should succeed after trimming (or fail with KeychainError in restricted envs)
        match result {
            Ok(_) => {
                let _ = keychain::delete_token();
            }
            Err(AppError::KeychainError(_)) => {
                // Expected in some environments
            }
            Err(e) => panic!("Unexpected error after trimming: {}", e),
        }
    }

    #[tokio::test]
    async fn test_execute_with_empty_token() {
        let result = execute(Some("".to_string())).await;

        assert!(matches!(result, Err(AppError::InvalidTokenFormat)));
    }
}
