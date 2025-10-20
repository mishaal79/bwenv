//! CLI module - Command-line interface definition and routing
//!
//! This module handles argument parsing and command dispatch.

use crate::auth;
use crate::bitwarden::sdk_provider::SdkProvider;
use crate::commands;
use crate::Result;
use clap::{Parser, Subcommand};

/// bwenv - Bitwarden Secrets Manager .env CLI
///
/// Manage your .env files using Bitwarden Secrets Manager
#[derive(Parser, Debug)]
#[command(name = "bwenv")]
#[command(about = "Manage .env files with Bitwarden Secrets Manager", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Authentication management
    Auth {
        #[command(subcommand)]
        command: AuthCommands,
    },

    /// Pull secrets from Bitwarden to .env file
    Pull {
        /// Project name or ID in Bitwarden
        #[arg(short, long)]
        project: String,

        /// Output file path (default: .env)
        #[arg(short, long, default_value = ".env")]
        output: String,

        /// Overwrite existing file
        #[arg(long)]
        force: bool,
    },

    /// Push .env file secrets to Bitwarden
    Push {
        /// Project name or ID in Bitwarden
        #[arg(short, long)]
        project: String,

        /// Input .env file path (default: .env)
        #[arg(short, long, default_value = ".env")]
        input: String,

        /// Overwrite existing secrets
        #[arg(long)]
        overwrite: bool,
    },

    /// List projects and secrets
    List {
        /// List secrets in a specific project
        #[arg(short, long)]
        project: Option<String>,
    },

    /// Initialize configuration
    Init,

    /// Show status of current project
    Status {
        /// Project name or ID
        #[arg(short, long)]
        project: String,

        /// Path to .env file to compare
        #[arg(short, long)]
        env_file: Option<String>,
    },

    /// Validate .env file format
    Validate {
        /// Input .env file path (default: .env)
        #[arg(short, long, default_value = ".env")]
        input: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum AuthCommands {
    /// Store Bitwarden access token in macOS Keychain
    Login {
        /// Access token (if not provided, will prompt securely)
        #[arg(short, long)]
        token: Option<String>,
    },

    /// Remove stored access token from keychain
    Logout,

    /// Check authentication status
    Status,

    /// Rotate access token (replace with new one)
    Rotate {
        /// New access token (if not provided, will prompt securely)
        #[arg(short, long)]
        token: Option<String>,
    },
}

/// Run the CLI application
pub async fn run() -> Result<()> {
    let cli = Cli::parse();

    // Dispatch to command handlers
    match cli.command {
        // Auth commands don't require SDK provider
        Commands::Auth { command } => match command {
            AuthCommands::Login { token } => commands::auth::login::execute(token).await,
            AuthCommands::Logout => commands::auth::logout::execute().await,
            AuthCommands::Status => commands::auth::status::execute().await,
            AuthCommands::Rotate { token } => commands::auth::rotate::execute(token).await,
        },

        // All other commands require authentication and SDK provider
        _ => {
            // Get access token using keychain-first approach
            let access_token = auth::get_access_token()?;

            // Create SDK provider (convert Zeroizing<String> to String)
            let provider = SdkProvider::new(access_token.to_string()).await?;

            // Dispatch to command handlers
            match cli.command {
                Commands::Pull {
                    project,
                    output,
                    force,
                } => commands::pull::execute(provider, &project, &output, force).await,
                Commands::Push {
                    project,
                    input,
                    overwrite,
                } => commands::push::execute(provider, &project, &input, overwrite).await,
                Commands::List { project } => {
                    commands::status::list(provider, project.as_deref()).await
                }
                Commands::Init => commands::init::execute().await,
                Commands::Status { project, env_file } => {
                    commands::status::execute(provider, &project, env_file.as_deref()).await
                }
                Commands::Validate { input } => commands::validate::execute(&input).await,
                Commands::Auth { .. } => unreachable!(), // Already handled above
            }
        }
    }
}
