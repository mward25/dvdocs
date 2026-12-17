mod cli;
mod cloner;
mod config;
mod index;
mod log;
mod server;
mod tui;
mod util;

use clap::{Parser, Subcommand};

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
        #[arg(short, long)]
        online: Option<bool>,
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

    let tui_mode = matches!(cli.command, Commands::Tui {});
    if tui_mode {
        crate::log::init_tui();
    } else {
        crate::log::init_cli();
    }

    match &cli.command {
        Commands::Add { url, name } => {
            cli::add_source(url, name)?;
        }
        Commands::Open { name, page, online } => {
            cli::open_source(name, page, *online)?;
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
        Commands::Serve { cmd } => match cmd {
            ServeCommands::Start {} => {
                cli::server_start().await;
            }
            ServeCommands::Up {} => {
                cli::server_up()?;
            }
            ServeCommands::Down {} => {
                cli::server_down()?;
            }
        },
    }
    Ok(())
}
