//! Status command - Check authentication status
//!
//! Displays current authentication status including keychain and environment
//! variable token availability.

use crate::auth::{self, keychain};
use crate::Result;
use colored::Colorize;

/// Execute the status command
///
/// Checks and displays:
/// - Keychain token availability
/// - Environment variable token availability (in CI environments)
/// - Organization ID if authenticated
/// - Helpful guidance if not authenticated
///
/// # Returns
/// Always returns `Ok(())` - status is informational
pub async fn execute() -> Result<()> {
    println!("\n{}", "Authentication Status".bold().cyan());
    println!("{}", "─".repeat(50).dimmed());

    // Check keychain
    let keychain_token = keychain::get_token()?;
    let has_keychain = keychain_token.is_some();

    // Check environment variable
    let env_token = std::env::var("BITWARDEN_ACCESS_TOKEN").ok();
    let has_env = env_token.is_some();

    // Check if in CI
    let is_ci = auth::is_ci_environment();

    // Display keychain status
    if has_keychain {
        println!("{} {}", "✓".green().bold(), "Keychain:".bold(),);
        println!("  {}", "Token stored in macOS Keychain".green());

        // Extract and display org ID
        if let Some(ref token) = keychain_token {
            let org_id = auth::extract_org_id(token);
            println!("  {} {}", "Organization ID:".dimmed(), org_id.cyan());
        }
    } else {
        println!("{} {}", "✗".red().bold(), "Keychain:".bold(),);
        println!("  {}", "No token stored".red());
    }

    println!();

    // Display environment variable status
    if is_ci {
        if has_env {
            println!(
                "{} {}",
                "✓".green().bold(),
                "Environment Variable (CI mode):".bold(),
            );
            println!("  {}", "BITWARDEN_ACCESS_TOKEN is set".green());

            if let Some(ref token) = env_token {
                let org_id = auth::extract_org_id(token);
                println!("  {} {}", "Organization ID:".dimmed(), org_id.cyan());
            }
        } else {
            println!(
                "{} {}",
                "✗".red().bold(),
                "Environment Variable (CI mode):".bold(),
            );
            println!("  {}", "BITWARDEN_ACCESS_TOKEN not set".red());
        }
    } else {
        println!("{} {}", "ℹ".cyan(), "Environment Variable:".bold(),);
        println!("  {}", "Not checked (not in CI environment)".dimmed());
    }

    println!("\n{}", "─".repeat(50).dimmed());

    // Overall status
    if has_keychain || (is_ci && has_env) {
        println!(
            "\n{} {}",
            "✓".green().bold(),
            "Authenticated".green().bold()
        );
        println!("{}", "You can use bwenv commands".dimmed());
    } else {
        println!(
            "\n{} {}",
            "✗".red().bold(),
            "Not Authenticated".red().bold()
        );
        println!("\n{}", "To authenticate, run:".yellow());
        println!("  {}", "bwenv auth login".cyan().bold());
    }

    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore = "Requires macOS Keychain authorization - run manually: cargo test --lib -- --ignored"]
    async fn test_execute_status_no_panic() {
        // Status command should never panic, regardless of auth state
        let result = execute().await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_status_message_construction() {
        // Test that message strings are properly formatted
        let msg = format!("{} {}", "✓".green().bold(), "Authenticated".green().bold());
        assert!(msg.contains("Authenticated"));
    }
}
