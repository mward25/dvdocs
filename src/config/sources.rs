use std::{
    fs,
    io::{self, Write},
    path,
};

use serde::{Deserialize, Serialize};
use url::Url;

use std::collections::HashMap;

use super::utils;

#[derive(Debug)]
pub enum SourcesError {
    Duplicate(String), // source name already present
    NotFound(String),  // handy for later (remove/view)
    UknownErr(String),
}

impl std::fmt::Display for SourcesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SourcesError::Duplicate(n) => write!(f, "source '{n}' already exists"),
            SourcesError::NotFound(n) => write!(f, "source '{n}' not found"),
            SourcesError::UknownErr(n) => write!(f, "Err not handled '{n}'!"),
        }
    }
}
impl std::error::Error for SourcesError {}

#[derive(Serialize, Deserialize)]
pub struct Source {
    /// Location
    url: Url,
    indexed: Option<bool>,
}

#[derive(Serialize, Deserialize)]
pub struct Sources {
    /// Name -> Source
    sources: HashMap<String, Source>,
}

impl Sources {
    pub fn new() -> Sources {
        Sources {
            sources: HashMap::new(),
        }
    }
    pub fn has_source(&self, name: &str) -> bool {
        return self.sources.get(name).is_some();
    }
    pub fn add_source(&mut self, name: String, url: Url) -> Result<(), SourcesError> {
        // Find name in sources.
        // if not found:
        if !self.has_source(&name) {
            //  - Add source
            self.sources.insert(
                name.to_string(),
                Source {
                    url: url.clone(),
                    indexed: None,
                },
            );
            Ok(())
        } else {
            // if found:
            //  - return error.
            Err(SourcesError::Duplicate(name.to_string()))
        }
    }
    pub fn open_source(&self, name: String) -> Result<(), SourcesError> {
        if self.has_source(&name) {
            match open::that(self.sources[&name].url.to_string()) {
                Ok(it) => it,
                Err(err) => return Err(SourcesError::UknownErr(err.to_string())),
            };
            Ok(())
        } else {
            Err(SourcesError::NotFound(name.to_string()))
        }
    }
    //@TODO: Plan is: For now, implement indexing here, but eventually, opening &
    //indexing will be moved to a separate function in another module, that module will
    //just take in this config as an arg.
    pub fn index_source(&mut self, name: String) -> Result<(), SourcesError> {
        if self.has_source(&name) {
            self.sources.get_mut(&name).unwrap().indexed = Some(true);
            //@TODO Implement indexer (probably in a separate file) and trigger indexer.
            Ok(())
        } else {
            Err(SourcesError::NotFound(name.to_string()))
        }
    }
}

pub fn ensure_sources_config_file() -> Result<(), io::Error> {
    utils::ensure_dvdoc_config_dir()?;
    fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(get_sources_config_file_path().unwrap())?;
    Ok(())
}

//@TODO Better error handling on this whole bloody thing!
fn get_sources_config_file_path() -> io::Result<path::PathBuf> {
    let config_dir = utils::get_dvdoc_config_dir()?;
    Ok(config_dir.join("sources.toml"))
}

fn get_sources_config_file() -> io::Result<fs::File> {
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(get_sources_config_file_path().unwrap())
}

/// NOTE: Must have valid source files first!
pub fn read_sources() -> io::Result<Sources> {
    let sources: String = std::fs::read_to_string(get_sources_config_file_path().unwrap())?;
    // If empty, return blank sources
    if sources.is_empty() {
        return Ok(Sources::new());
    }
    let sources: Result<Sources, toml::de::Error> = toml::de::from_str(sources.as_str());
    if sources.is_err() {
        eprint!("Error reading toml!");
        eprint!("Message: {}", sources.err().unwrap());
        return Err(io::Error::other("Error parsing toml :("));
    }
    return Ok(sources.unwrap());
}

pub fn write_sources(sources_v: &Sources) -> io::Result<()> {
    let mut sources_file = get_sources_config_file()?;
    sources_file.write_all(&toml::to_string_pretty(sources_v).unwrap().into_bytes())?;
    sources_file.sync_all()?;
    Ok(())
}
