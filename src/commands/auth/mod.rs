//! Auth commands module - Authentication management commands
//!
//! Provides commands for managing Bitwarden access tokens:
//! - `login` - Store access token in macOS Keychain
//! - `logout` - Remove access token from keychain
//! - `status` - Check authentication status
//! - `rotate` - Replace existing token with a new one

pub mod login;
pub mod logout;
pub mod rotate;
pub mod status;
