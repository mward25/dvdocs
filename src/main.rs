mod cli;
mod cloner;
mod config;
mod index;
mod server;
mod tui;
mod util;

use std::{
    os::unix::process::CommandExt,
    process::{Command, Stdio},
};

use clap::{Parser, Subcommand};

use crate::server::detect_running;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum ServeCommands {
    #[command(about = "Run the actual server process")]
    Start {},
    #[command(about = "Start server if it has not already started")]
    Up {},
    #[command(about = "Stop server if it's started")]
    Down {},
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Add a documentation source")]
    Add {
        //@TODO Check over these options and see if they really need to be optional.
        url: Option<String>,
        #[arg(short, long)]
        name: Option<String>,
    },
    #[command(about = "Opens a documentation sources page")]
    Open {
        /// Name of source
        name: String,
        #[arg(short, long)]
        page: Option<u32>,
    },
    #[command(about = "Indexes a source")]
    Index { name: Option<String> },
    #[command(about = "Makes an offline clone of a source")]
    Clone { name: String },
    #[command(about = "Searches A source")]
    Search {
        query: String,
        #[arg(short, long)]
        name: Option<String>,
    },
    #[command(about = "Prints a list of all sources")]
    List {},
    #[command(about = "Launch TUI")]
    Tui {},
    #[command(about = "Start Server")]
    Serve {
        #[command(subcommand)]
        cmd: ServeCommands,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ensure necessary directories are created so we don't have to worry about 'em :D
    config::utils::ensure_dvdoc_config_dir()?;
    config::sources::ensure_sources_config_file()?;
    let cli = Cli::parse();

    match &cli.command {
        Commands::Add { url, name } => {
            cli::add_source(url, name)?;
        }
        Commands::Open { name, page } => {
            cli::open_source(name, page)?;
        }
        Commands::Index { name } => {
            cli::index_source(name).await?;
        }
        Commands::Search { name, query } => {
            cli::search(name, query)?;
        }
        Commands::Tui {} => {
            tui::run_tui()?;
        }
        Commands::List {} => {
            cli::list_sources()?;
        }
        Commands::Clone { name } => {
            cli::clone_source(name).await?;
        }
        Commands::Serve { cmd } => {
            match cmd {
                ServeCommands::Start {} => server::start().await,
                ServeCommands::Up {} => {
                    if !detect_running() {
                        Command::new(std::env::current_exe()?)
                            .args(["serve", "start"])
                            .stdin(Stdio::null())
                            .stdout(Stdio::null())
                            .stderr(Stdio::null())
                            // Detach process
                            .process_group(0)
                            .spawn()?;
                        eprintln!("Serving on '{}'", server::default_server_url());
                    } else {
                        eprintln!("Server already started. Ignored.");
                    }
                }
                ServeCommands::Down {} => {
                    if !detect_running() {
                        return Err("Err: Cannot stop server that's not running".into());
                    } else {
                        server::stop();
                    }
                }
            }
        }
    }
    Ok(())
}
