mod config;



use std::str::FromStr;

use clap::{Error, Parser, Subcommand, error::ErrorKind};
use url::Url;

use crate::config::sources;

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






fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ensure necessary directories are created so we son't have to worry about 'em :D
    config::utils::ensure_dvdoc_config_dir()?;
    config::sources::ensure_sources_config_file()?;
    // println!("Hello, world!");
    let cli = Cli::parse();

    match &cli.command {
        Commands::Add { url } => {
            if url.is_none() {
                //@TODO Better error type
                return Err("Error! URL cannot be none!".into());
            }
            eprintln!("Adding yet to be implemented!");
            let url = url.clone().unwrap();
            // @TODO Config Writing
            // NOTE: Deviating from original spec: All sources now will be stored in
            // CONFIG_PATH/dvdoc/sources.toml
            // Need toml config
            // 1. load config
            let mut sources_list = config::sources::read_sources()?;
            sources_list.add_source(url.to_string(), Url::from_str(&url).unwrap())?;
            // 2. add source
            eprintln!("Added source!");
            // 3. write config
            eprintln!("Added source!");
            sources::write_sources(&sources_list)?;
        }
    }
    Ok(())
}
