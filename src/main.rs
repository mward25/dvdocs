mod config;
mod index;

use std::str::FromStr;

use clap::{Error, Parser, Subcommand, error::ErrorKind};
use url::Url;

use crate::config::sources;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    ///@TODO Make it a url source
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
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ensure necessary directories are created so we son't have to worry about 'em :D
    config::utils::ensure_dvdoc_config_dir()?;
    config::sources::ensure_sources_config_file()?;
    // println!("Hello, world!");
    let cli = Cli::parse();

    match &cli.command {
        Commands::Add { url, name } => {
            if url.is_none() {
                //@TODO Better error type
                return Err("Error! URL cannot be none!".into());
            }
            let mut url = url.clone().unwrap();
            if !url.contains(":") {
                url = "file://".to_string() + &url;
            }
            // @TODO Config Writing
            // NOTE: Deviating from original spec: All sources now will be stored in
            // CONFIG_PATH/dvdoc/sources.toml
            // Need toml config
            // 1. load config
            let mut sources_list = config::sources::read_sources()?;
            let source_name = name.clone().unwrap_or_else(|| url.clone());
            // 2. add source
            sources_list.add_source(source_name, Url::from_str(&url).unwrap())?;
            // 3. write config
            sources::write_sources(&sources_list)?;
        }
        Commands::Open { name, page } => {
            // if name.is_none() {
            //     return Err("Name cannot be none!".into());
            // }
            let sources_list = config::sources::read_sources()?;
            let name = name.clone();
            let source = sources_list.get_source(&name)?;
            match page {
                Some(page) => {
                    index::open_page(&source, &name, &page)?;
                }
                None => {
                    index::open_source(&source)?;
                }
            }
            let mut sources_list = config::sources::read_sources()?;
            // sources_list.open_source(name.clone().unwrap())?;
        }
        Commands::Index { name } => {
            if name.is_none() {
                //@TODO Maybe have index without any args re-index.
                return Err("Name not specified!".into());
            }
            let name = name.clone().unwrap();
            let mut sources_list = config::sources::read_sources()?;
            let source = sources_list.get_source(&name)?;
            index::index_source(name, source.url)?;
            // if !sources_list.has_source(&name) {
            //     // Just updates config
            //     sources_list.index_source(name)?;
            // } else {
            //     return Err("No source found!".into());
            // }
            sources::write_sources(&sources_list)?;
        }
    }
    Ok(())
}
