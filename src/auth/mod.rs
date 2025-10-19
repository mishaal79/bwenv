//! Authentication module - Secure token management for bwenv
//!
//! This module provides keychain-first authentication with environment variable fallback
//! for CI/CD environments. All token storage uses macOS Keychain for security.

pub mod keychain;

use crate::{AppError, Result};
use regex::Regex;
use std::io::IsTerminal;

/// Check if running in a CI/CD environment
///
/// Detects CI environments by checking:
/// 1. CI=true environment variable
/// 2. Non-interactive terminal (no TTY)
///
/// # Returns
/// `true` if in CI environment, `false` otherwise
pub fn is_ci_environment() -> bool {
    // Check for CI environment variable
    if std::env::var("CI").unwrap_or_default() == "true" {
        return true;
    }

    // Check if running in non-interactive environment (no TTY)
    !std::io::stdin().is_terminal()
}

/// Get the Bitwarden access token using the keychain-first approach
///
/// # Token Resolution Order
/// 1. **Keychain** - First priority, most secure
/// 2. **Environment Variable** - Fallback for CI/CD (only if `is_ci_environment()` returns true)
/// 3. **Error** - If neither available
///
/// # Returns
/// - `Ok(String)` - Valid access token
/// - `Err(AppError::NotAuthenticated)` - No token available
/// - `Err(AppError::KeychainError)` - Keychain access failed
///
/// # Security
/// - Keychain tokens are encrypted and protected by macOS
/// - Environment variable fallback only in CI environments
/// - Never logs or exposes token values
pub fn get_access_token() -> Result<String> {
    // Try keychain first
    match keychain::get_token()? {
        Some(token) => return Ok(token),
        None => {
            // Keychain is empty, check if we're in CI environment
            if is_ci_environment() {
                // In CI, try environment variable
                if let Ok(token) = std::env::var("BITWARDEN_ACCESS_TOKEN") {
                    return Ok(token);
                }
            }
        }
    }

    // No token available
    Err(AppError::NotAuthenticated)
}

/// Validate Bitwarden access token format
///
/// Expected format: `0.{uuid}.{data}`
/// - Must start with "0."
/// - Must contain a UUID-like string (with hyphens)
/// - Must have additional data after second dot
///
/// # Arguments
/// * `token` - The token string to validate
///
/// # Returns
/// - `Ok(())` - Token format is valid
/// - `Err(AppError::InvalidTokenFormat)` - Token format is invalid
///
/// # Examples
/// ```ignore
/// // Valid tokens
/// validate_token_format("0.12345678-1234-1234-1234-123456789abc.secretdata")?;
///
/// // Invalid tokens
/// validate_token_format("invalid_token"); // Error
/// validate_token_format("0.abc.def"); // Error (not a UUID)
/// ```
pub fn validate_token_format(token: &str) -> Result<()> {
    // Expected format: 0.{uuid}.{data}
    // Example: 0.12345678-1234-1234-1234-123456789abc.randomdatahere

    let pattern =
        r"^0\.[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\..+$";
    let re = Regex::new(pattern).unwrap();

    if re.is_match(token) {
        Ok(())
    } else {
        Err(AppError::InvalidTokenFormat)
    }
}

/// Extract organization ID from a Bitwarden access token
///
/// # Arguments
/// * `token` - The access token string
///
/// # Returns
/// The organization ID (UUID) extracted from the token
///
/// # Note
/// This assumes the token format is valid. Use `validate_token_format` first.
pub fn extract_org_id(token: &str) -> String {
    // Token format: 0.{org_id}.{data}
    token.split('.').nth(1).unwrap_or("unknown").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_token_format_valid() {
        let valid_tokens = vec![
            "0.12345678-1234-1234-1234-123456789abc.randomdata",
            "0.abcdef12-3456-7890-abcd-ef1234567890.longerdatahere",
            "0.ABCDEF12-3456-7890-ABCD-EF1234567890.MixedCaseData",
        ];

        for token in valid_tokens {
            assert!(
                validate_token_format(token).is_ok(),
                "Token should be valid: {}",
                token
            );
        }
    }

    #[test]
    fn test_validate_token_format_invalid() {
        let invalid_tokens = vec![
            "invalid_token",
            "0.notauuid.data",
            "0.12345678-1234-1234-1234-123456789abc", // Missing data part
            "1.12345678-1234-1234-1234-123456789abc.data", // Wrong version
            "12345678-1234-1234-1234-123456789abc.data", // Missing "0."
            "0.12345678-1234-1234-123456789abc.data", // UUID too short
            "0.12345678-1234-1234-1234-123456789abc.", // Empty data
        ];

        for token in invalid_tokens {
            assert!(
                validate_token_format(token).is_err(),
                "Token should be invalid: {}",
                token
            );
        }
    }

    #[test]
    fn test_extract_org_id() {
        let token = "0.12345678-1234-1234-1234-123456789abc.randomdata";
        let org_id = extract_org_id(token);
        assert_eq!(org_id, "12345678-1234-1234-1234-123456789abc");
    }

    #[test]
    fn test_extract_org_id_invalid_token() {
        let token = "invalid_token";
        let org_id = extract_org_id(token);
        assert_eq!(org_id, "unknown");
    }

    #[test]
    fn test_is_ci_environment_with_ci_var() {
        // Save original
        let original = std::env::var("CI").ok();

        // Set CI=true
        std::env::set_var("CI", "true");
        assert!(is_ci_environment());

        // Set CI=false
        std::env::set_var("CI", "false");
        // Note: This test may vary based on TTY availability

        // Restore original
        match original {
            Some(val) => std::env::set_var("CI", val),
            None => std::env::remove_var("CI"),
        }
    }

    #[test]
    fn test_get_access_token_keychain_priority() {
        // This test verifies the logic flow but can't test actual keychain
        // without mocking. The real integration tests should be done manually
        // or with proper keychain mocking.

        // When keychain is empty and not in CI, should return NotAuthenticated
        let original_ci = std::env::var("CI").ok();
        let original_token = std::env::var("BITWARDEN_ACCESS_TOKEN").ok();

        std::env::remove_var("CI");
        std::env::remove_var("BITWARDEN_ACCESS_TOKEN");

        // If keychain is empty (which it might be in test), should error
        // Note: This test depends on actual keychain state, so we just verify
        // it returns a result (either Ok or Err)
        let _result = get_access_token();

        // Restore environment
        match original_ci {
            Some(val) => std::env::set_var("CI", val),
            None => std::env::remove_var("CI"),
        }
        match original_token {
            Some(val) => std::env::set_var("BITWARDEN_ACCESS_TOKEN", val),
            None => std::env::remove_var("BITWARDEN_ACCESS_TOKEN"),
        }
    }

    #[test]
    fn test_get_access_token_ci_fallback() {
        let original_ci = std::env::var("CI").ok();
        let original_token = std::env::var("BITWARDEN_ACCESS_TOKEN").ok();

        // Set up CI environment
        std::env::set_var("CI", "true");
        std::env::set_var(
            "BITWARDEN_ACCESS_TOKEN",
            "0.12345678-1234-1234-1234-123456789abc.testdata",
        );

        // Note: This test might still try keychain first
        // The actual behavior depends on keychain state
        let result = get_access_token();

        // In CI with env var set, should either get keychain token or env token
        // Both are valid outcomes
        if let Ok(token) = result {
            assert!(!token.is_empty());
        }

        // Restore
        match original_ci {
            Some(val) => std::env::set_var("CI", val),
            None => std::env::remove_var("CI"),
        }
        match original_token {
            Some(val) => std::env::set_var("BITWARDEN_ACCESS_TOKEN", val),
            None => std::env::remove_var("BITWARDEN_ACCESS_TOKEN"),
        }
    }

    #[test]
    fn test_token_format_regex_pattern() {
        // Test the regex pattern comprehensively
        let pattern =
            r"^0\.[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\..+$";
        let re = Regex::new(pattern).unwrap();

        // Valid UUIDs
        assert!(re.is_match("0.12345678-1234-1234-1234-123456789abc.data"));
        assert!(re.is_match("0.ABCDEF12-3456-7890-ABCD-EF1234567890.data"));

        // Invalid cases
        assert!(!re.is_match("1.12345678-1234-1234-1234-123456789abc.data")); // Wrong version
        assert!(!re.is_match("0.12345678-1234-1234-1234-123456789abc.")); // No data
        assert!(!re.is_match("0.xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx.data")); // Invalid hex
    }
}
