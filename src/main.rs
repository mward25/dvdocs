use std::{process::ExitCode};

use clap::{Parser, Subcommand};
use url::Url;
use dirs::config_dir;

use serde::{Serialize,Deserialize};

#[derive(Parser)]
struct Cli {
    
    #[command(subcommand)]
    command: Commands
}

#[derive(Subcommand)]
enum Commands {
    ///@TODO Make it a url source
    #[command(about="Add a documentation source")]
    Add { url: Option<String> }
}

#[derive(Serialize, Deserialize)]
struct Source {
    name: String,
    /// Location
    url: Url
}

#[derive(Serialize, Deserialize)]
struct Sources {
    // Vector<Source>
    sources: Vec<Source>
}

fn main() -> ExitCode {
    // println!("Hello, world!");
    let cli = Cli::parse();

    let config_dir = config_dir();

    if config_dir.is_none() {
        eprintln!("Error: config dir is none!");
        return ExitCode::FAILURE;
    }

    let config_dir: std::path::PathBuf = config_dir.unwrap();

    match &cli.command {
        Commands::Add { url } => {
            eprintln!("Adding yet to be implemented!");
            // @TODO path
            // @TODO Config Writing
            // NOTE: Deviating from original spec: All sources now will be stored in
            // CONFIG_PATH/dvdoc/sources.toml
            // Need toml config
            // 1. load config
            //  - get config loc

            // 2. add source
            // 3. write config
        }
    }
    return ExitCode::SUCCESS;
}
