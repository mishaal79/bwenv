//! Keychain module - macOS Keychain integration for secure token storage
//!
//! This module provides secure storage and retrieval of Bitwarden access tokens
//! using the macOS Keychain via the keyring crate.

use crate::{AppError, Result};
use keyring::Entry;
use zeroize::Zeroizing;

/// Service name for keychain entries
const SERVICE_NAME: &str = "com.bwenv.bitwarden";

/// Account name for keychain entries
const ACCOUNT_NAME: &str = "default";

/// Store a Bitwarden access token in the macOS Keychain
///
/// # Arguments
/// * `token` - The access token to store (never logged or exposed)
///
/// # Security
/// - Token is stored encrypted in macOS Keychain
/// - Requires user authentication on first access
/// - Protected by macOS security policies
///
/// # Errors
/// Returns `AppError::KeychainError` if keychain storage fails
pub fn store_token(token: &str) -> Result<()> {
    let entry = Entry::new(SERVICE_NAME, ACCOUNT_NAME)
        .map_err(|e| AppError::KeychainError(format!("Failed to create keychain entry: {}", e)))?;

    entry.set_password(token).map_err(|e| {
        AppError::KeychainError(format!("Failed to store token in keychain: {}", e))
    })?;

    Ok(())
}

/// Retrieve the Bitwarden access token from the macOS Keychain
///
/// Returns a Zeroizing<String> that automatically clears the token
/// from memory when dropped.
///
/// # Returns
/// - `Ok(Some(Zeroizing<String>))` - Token found and retrieved successfully
/// - `Ok(None)` - No token stored in keychain
/// - `Err(AppError)` - Keychain access error
///
/// # Security
/// - May prompt user for keychain access on first retrieval
/// - Token is retrieved securely from encrypted storage
/// - Token is automatically cleared from memory when dropped
pub fn get_token() -> Result<Option<Zeroizing<String>>> {
    let entry = Entry::new(SERVICE_NAME, ACCOUNT_NAME)
        .map_err(|e| AppError::KeychainError(format!("Failed to create keychain entry: {}", e)))?;

    match entry.get_password() {
        Ok(password) => Ok(Some(Zeroizing::new(password))),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(AppError::KeychainError(format!(
            "Failed to retrieve token from keychain: {}",
            e
        ))),
    }
}

/// Delete the Bitwarden access token from the macOS Keychain
///
/// # Returns
/// - `Ok(())` - Token deleted successfully or didn't exist
/// - `Err(AppError)` - Keychain deletion error
pub fn delete_token() -> Result<()> {
    let entry = Entry::new(SERVICE_NAME, ACCOUNT_NAME)
        .map_err(|e| AppError::KeychainError(format!("Failed to create keychain entry: {}", e)))?;

    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()), // Already deleted, not an error
        Err(e) => Err(AppError::KeychainError(format!(
            "Failed to delete token from keychain: {}",
            e
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_and_account_constants() {
        assert_eq!(SERVICE_NAME, "com.bwenv.bitwarden");
        assert_eq!(ACCOUNT_NAME, "default");
    }

    // Tests requiring macOS Keychain authorization
    // These are ignored in CI but can be run manually with: cargo test -- --ignored

    const TEST_SERVICE: &str = "com.bwenv.bitwarden.test";

    fn cleanup_test_entry() {
        let entry = Entry::new(TEST_SERVICE, ACCOUNT_NAME).ok();
        if let Some(e) = entry {
            let _ = e.delete_credential();
        }
    }

    /// Test storing and retrieving a token from macOS Keychain.
    ///
    /// **Manual Test**: Run with `cargo test -- --ignored`
    /// **Requires**: macOS Keychain access (authorization prompt will appear)
    #[test]
    #[ignore = "Requires macOS Keychain authorization prompt"]
    fn test_store_and_retrieve_token() {
        cleanup_test_entry();

        let test_token = "0.12345678-1234-1234-1234-123456789abc.test_data_here";

        // Override SERVICE_NAME for testing
        let entry = Entry::new(TEST_SERVICE, ACCOUNT_NAME).unwrap();
        entry.set_password(test_token).unwrap();

        let retrieved = entry.get_password().unwrap();
        assert_eq!(retrieved, test_token);

        cleanup_test_entry();
    }

    /// Test retrieving a non-existent token returns None.
    ///
    /// **Manual Test**: Run with `cargo test -- --ignored`
    /// **Requires**: macOS Keychain access
    #[test]
    #[ignore = "Requires macOS Keychain authorization prompt"]
    fn test_get_nonexistent_token() {
        cleanup_test_entry();

        let entry = Entry::new(TEST_SERVICE, ACCOUNT_NAME).unwrap();

        match entry.get_password() {
            Err(keyring::Error::NoEntry) => {} // Expected
            Ok(_) => panic!("Should not find token"),
            Err(e) => panic!("Unexpected error: {}", e),
        }

        cleanup_test_entry();
    }

    /// Test deleting a token from macOS Keychain.
    ///
    /// **Manual Test**: Run with `cargo test -- --ignored`
    /// **Requires**: macOS Keychain access
    #[test]
    #[ignore = "Requires macOS Keychain authorization prompt"]
    fn test_delete_token() {
        cleanup_test_entry();

        let test_token = "0.12345678-1234-1234-1234-123456789abc.test_data";

        let entry = Entry::new(TEST_SERVICE, ACCOUNT_NAME).unwrap();
        entry.set_password(test_token).unwrap();

        // Verify stored
        assert!(entry.get_password().is_ok());

        // Delete
        entry.delete_credential().unwrap();

        // Verify deleted
        match entry.get_password() {
            Err(keyring::Error::NoEntry) => {} // Expected
            _ => panic!("Token should be deleted"),
        }

        cleanup_test_entry();
    }

    /// Test deleting a non-existent token is idempotent.
    ///
    /// **Manual Test**: Run with `cargo test -- --ignored`
    /// **Requires**: macOS Keychain access
    #[test]
    #[ignore = "Requires macOS Keychain authorization prompt"]
    fn test_delete_nonexistent_token() {
        cleanup_test_entry();

        let entry = Entry::new(TEST_SERVICE, ACCOUNT_NAME).unwrap();

        // Deleting non-existent entry should not error
        match entry.delete_credential() {
            Ok(()) => {}                       // Expected
            Err(keyring::Error::NoEntry) => {} // Also acceptable
            Err(e) => panic!("Unexpected error: {}", e),
        }

        cleanup_test_entry();
    }
}
