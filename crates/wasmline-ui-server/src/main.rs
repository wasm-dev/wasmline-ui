mod api;
mod app;
mod assets;
mod build;
mod cli_ops;
mod compiler_cache;
mod config;
mod daemon;
mod db;
mod github;
mod state;
mod storage;
mod update;
mod webhooks;
mod wlm;

use anyhow::anyhow;
use clap::Parser;

use crate::config::{Cli, Command, Config};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "wasmline_ui=info,tower_http=info".into()),
        )
        .init();

    let cli = Cli::parse();
    match cli.command {
        None => {
            let config = Config::from_serve(cli.serve);
            app::run_server(config).await?;
        }
        Some(Command::Serve(args)) => {
            let config = Config::from_serve(args);
            app::run_server(config).await?;
        }
        Some(Command::Web(args)) => {
            let (config, generated_token) =
                Config::from_web(args).map_err(|message| anyhow!(message))?;
            if generated_token {
                if let Some(token) = &config.auth_token {
                    println!("Auth token for LAN mode: {token}");
                }
            }
            app::run_server(config).await?;
        }
        Some(Command::Daemon(args)) => {
            daemon::daemon_action(args.action)?;
        }
        Some(Command::Status(args)) => {
            app::probe_status(args).await?;
        }
        Some(Command::Update(args)) => {
            update::run_cli_update(args).await?;
        }
        Some(Command::Analyze(args)) => {
            cli_ops::run_analyze(args)?;
        }
        Some(Command::Inspect(args)) => {
            cli_ops::run_inspect(args)?;
        }
        Some(Command::Diff(args)) => {
            cli_ops::run_diff(args)?;
        }
        Some(Command::Keygen(args)) => {
            cli_ops::run_keygen(args)?;
        }
        Some(Command::Compilers(args)) => {
            cli_ops::run_compilers(args).await?;
        }
        Some(Command::Gc(args)) => {
            cli_ops::run_gc(args).await?;
        }
    }
    Ok(())
}
