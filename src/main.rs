mod cli;
mod cloner;
mod config;
mod index;
mod log;
mod mcp;
mod server;
mod tui;
mod util;
mod wikify;

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{ArgValueCompleter, CompleteEnv};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    #[arg(short, long, global = true)]
    skip_prompts: bool,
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
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: String,
        #[arg(short, long)]
        page: Option<u32>,
        #[arg(short, long)]
        online: bool,
    },
    #[command(about = "Removes a source completely (including indexes, clones, and wiki's)")]
    Remove {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: String,
    },
    #[command(about = "Indexes a source")]
    Index {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: Option<String>,
    },
    #[command(about = "Re-indexes sources")]
    Reindex {
        #[arg(short, long)]
        if_needed: bool,
    },
    #[command(about = "Removes a source from the index")]
    Unindex {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: String,
    },
    #[command(about = "Makes an offline clone of a source")]
    Clone {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: String,
    },
    #[command(about = "Reclones existing sources that are configured to be cloned")]
    Reclone {},
    #[command(about = "Removes a clone of a source")]
    Unclone {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: String,
    },
    #[command(about = "Turns a cloned source into a searchable markdown wiki")]
    Wikify {
        #[arg(add = ArgValueCompleter::new(cli::source_completions_offline))]
        name: String,
    },
    #[command(about = "Removes an existing wiki")]
    Unwikify {
        #[arg(add = ArgValueCompleter::new(cli::source_completions_offline))]
        name: String,
    },
    #[command(about = "Prints directory wiki is stored in")]
    WikiDir {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: Option<String>,
    },
    #[command(about = "Render a single page in markdown")]
    Render {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: String,
        page: u32,
    },
    #[command(about = "Searches A source")]
    Search {
        query: String,
        #[arg(short, long, add = ArgValueCompleter::new(cli::source_completions))]
        name: Option<String>,
        #[arg(short, long)]
        json: bool,
        #[arg(short, long)]
        limit: Option<u32>,
    },
    #[command(about = "Prints a list of all sources")]
    List {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: Option<String>,
        #[arg(short, long)]
        json: bool,
    },
    #[command(about = "Gets the offline url for a particular source or page")]
    OfflineUrl {
        #[arg(add = ArgValueCompleter::new(cli::source_completions))]
        name: Option<String>,
        page: Option<u32>,
    },
    #[command(about = "Reclones and Reindexes so your data matches your config.")]
    Refresh {},
    #[command(about = "Launch TUI")]
    Tui {},
    #[command(about = "Start Server")]
    Serve {
        #[command(subcommand)]
        cmd: ServeCommands,
    },
    #[command(about = "Start MCP Server (stdio)")]
    Mcp {},
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ensure necessary directories are created so we don't have to worry about 'em :D
    config::utils::ensure_dvdoc_config_dir()?;
    config::sources::ensure_sources_config_file()?;
    CompleteEnv::with_factory(Cli::command).complete();
    let cli = Cli::parse();

    let command = cli.command.unwrap_or(Commands::Tui {});
    let tui_mode = matches!(command, Commands::Tui {});
    if tui_mode {
        crate::log::init_tui();
    } else {
        crate::log::init_cli();
    }

    let skip_prompts = cli.skip_prompts;
    match &command {
        Commands::Add { url, name } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::add_source(url, name)?;
        }
        Commands::Open { name, page, online } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::open_source(name, page, *online)?;
        }
        Commands::Index { name } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::index_source(name).await?;
        }
        Commands::Unindex { name } => {
            cli::unindex(name)?;
        }
        Commands::Search {
            name,
            query,
            json,
            limit,
        } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::search(name, query, *json, limit)?;
        }
        Commands::Tui {} => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            tui::run_tui()?;
        }
        Commands::List { json, name } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            match name {
                Some(name) => {
                    cli::list_pages(name, *json)?;
                }
                None => {
                    cli::list_sources(*json)?;
                }
            }
        }
        Commands::Clone { name } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::clone_source(name).await?;
        }
        Commands::Unclone { name } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::unclone(name)?;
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
        Commands::Reindex { if_needed } => {
            cli::reindex(!if_needed).await?;
        }
        Commands::Wikify { name } => {
            cli::wikify(name)?;
        }
        Commands::Unwikify { name } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::unwikify(name)?;
        }
        Commands::WikiDir { name } => {
            cli::wiki_dir(name)?;
        }
        Commands::Render { name, page } => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::render(name, *page)?;
        }
        Commands::Mcp {} => {
            cli::start_mcp().await?;
        }
        Commands::OfflineUrl { name, page } => {
            cli::offline_url(name, page)?;
        }
        Commands::Remove { name } => {
            cli::remove_source(name)?;
        }
        Commands::Reclone {} => {
            cli::prompt_reindex_if_needed(skip_prompts).await?;
            cli::reclone().await?;
        }
        Commands::Refresh {} => {
            cli::refresh().await?;
        }
    }
    Ok(())
}
