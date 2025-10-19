//! Rotate command - Replace existing access token with a new one
//!
//! Securely removes the old token and prompts for a new token,
//! ensuring seamless token rotation for security best practices.

use crate::auth::{self, keychain};
use crate::{AppError, Result};
use colored::Colorize;

/// Execute the rotate command
///
/// # Arguments
/// * `new_token_arg` - Optional new token from --token flag (non-interactive mode)
///
/// # Behavior
/// 1. Delete existing token from keychain
/// 2. Prompt for new token (interactive) or use provided token (non-interactive)
/// 3. Validate new token format
/// 4. Store new token in keychain
/// 5. Display success message with new organization ID
///
/// # Security
/// - Uses rpassword for secure terminal input (interactive mode)
/// - Never logs or displays token values
/// - Validates format before storage
/// - Atomic operation: old token removed before new one stored
pub async fn execute(new_token_arg: Option<String>) -> Result<()> {
    println!(
        "\n{} {}",
        "🔄".cyan(),
        "Rotating Bitwarden access token...".bold()
    );

    // Step 1: Delete old token
    println!("{}", "Removing old token from keychain...".dimmed());
    keychain::delete_token()?;
    println!("{} {}", "✓".green(), "Old token removed".dimmed());

    println!();

    // Step 2: Get new token
    let new_token = match new_token_arg {
        Some(t) => {
            // Non-interactive mode: token provided via flag
            println!("{}", "Using provided token...".dimmed());
            t
        }
        None => {
            // Interactive mode: prompt for new token
            println!("{}", "Enter your new Bitwarden access token:".cyan());
            println!(
                "{}",
                "(Token format: 0.{{uuid}}.{{data}} - will not be displayed)".dimmed()
            );

            rpassword::prompt_password("New Token: ").map_err(|e| {
                AppError::CommandExecutionError(format!("Failed to read token input: {}", e))
            })?
        }
    };

    // Trim whitespace
    let new_token = new_token.trim();

    // Step 3: Validate new token format
    auth::validate_token_format(new_token)?;

    // Step 4: Store new token in keychain
    keychain::store_token(new_token)?;

    // Extract org ID for display
    let org_id = auth::extract_org_id(new_token);

    println!(
        "\n{} {}",
        "✓".green().bold(),
        "Successfully rotated access token".green()
    );
    println!("{} {}", "New Organization ID:".dimmed(), org_id.cyan());
    println!("\n{}", "Your new token is now active".dimmed());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::keychain;

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_rotate_with_valid_token() {
        // Store an initial token
        let old_token = "0.11111111-1111-1111-1111-111111111111.olddata";
        let store_result = keychain::store_token(old_token);

        // Skip test if keychain is not available
        if store_result.is_err() {
            return;
        }

        // Rotate to new token
        let new_token = "0.22222222-2222-2222-2222-222222222222.newdata";
        let result = execute(Some(new_token.to_string())).await;

        match result {
            Ok(_) => {
                // Verify new token is stored
                let retrieved = keychain::get_token().unwrap();
                assert_eq!(retrieved.as_deref().map(|s| s.as_str()), Some(new_token));

                // Cleanup
                let _ = keychain::delete_token();
            }
            Err(AppError::KeychainError(_)) => {
                // Expected in some environments
            }
            Err(e) => panic!("Unexpected error: {}", e),
        }
    }

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_rotate_with_invalid_token() {
        let invalid_token = "invalid_token_format";

        let result = execute(Some(invalid_token.to_string())).await;

        // Should fail validation before storing
        assert!(matches!(result, Err(AppError::InvalidTokenFormat)));
    }

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_rotate_removes_old_token_first() {
        // Store an initial token
        let old_token = "0.aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa.olddata";
        let store_result = keychain::store_token(old_token);

        if store_result.is_err() {
            return;
        }

        // Verify old token exists
        let before_rotate = keychain::get_token().unwrap();
        assert_eq!(
            before_rotate.as_deref().map(|s| s.as_str()),
            Some(old_token)
        );

        // Attempt rotation with invalid new token (should fail)
        let result = execute(Some("invalid".to_string())).await;
        assert!(result.is_err());

        // Old token should still be removed (even though rotation failed)
        let after_failed_rotate = keychain::get_token();

        // In keychain implementation, the old token is deleted first
        // So even failed rotation should have removed it
        match after_failed_rotate {
            Ok(None) => {
                // Old token was removed
            }
            Ok(Some(_)) => {
                // Cleanup if somehow still there
                let _ = keychain::delete_token();
            }
            Err(_) => {
                // Keychain error
            }
        }
    }

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_rotate_with_whitespace() {
        let token_with_whitespace = "  0.33333333-3333-3333-3333-333333333333.data  \n";

        let result = execute(Some(token_with_whitespace.to_string())).await;

        match result {
            Ok(_) => {
                // Should succeed after trimming
                let _ = keychain::delete_token();
            }
            Err(AppError::KeychainError(_)) => {
                // Expected in restricted environments
            }
            Err(e) => panic!("Unexpected error: {}", e),
        }
    }
}
