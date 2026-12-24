use std::{
    collections::BTreeMap,
    fs,
    io::{self},
    path,
};

use serde::{Deserialize, Serialize};
use url::Url;

use super::utils;

#[derive(PartialEq, derive_more::Display)]
pub enum SourceType {
    Website,
    Directory,
    Undefined,
}

#[derive(Debug)]
pub enum SourcesError {
    Duplicate(String), // source name already present
    NotFound(String),  // handy for later (remove/view)
}

impl std::fmt::Display for SourcesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SourcesError::Duplicate(n) => write!(f, "source '{n}' already exists"),
            SourcesError::NotFound(n) => write!(f, "source '{n}' not found"),
        }
    }
}
impl std::error::Error for SourcesError {}

#[derive(Serialize, Deserialize, Clone)]
pub struct Source {
    /// Location
    pub url: Url,
    pub indexed: Option<bool>,
    pub offline: Option<bool>,
}

impl Source {
    pub fn src_type(&self) -> SourceType {
        if self.url.scheme() == "http" || self.url.scheme() == "https" {
            SourceType::Website
        } else if self.url.scheme() == "file" {
            SourceType::Directory
        } else {
            SourceType::Undefined
        }
    }
    pub fn indexed_str(&self) -> &str {
        match self.is_indexed() {
            true => "yes",
            false => "no",
        }
    }
    pub fn is_indexed(&self) -> bool {
        match self.indexed {
            Some(indexed) => match indexed {
                true => true,
                false => false,
            },
            None => false,
        }
    }
    pub fn is_offline(&self) -> bool {
        match self.offline {
            Some(offline) => match offline {
                true => true,
                false => false,
            },
            None => false,
        }
    }
    pub fn offline_str(&self) -> &str {
        match self.is_offline() {
            true => "yes",
            false => "no",
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Sources {
    /// Name -> Source
    pub sources: BTreeMap<String, Source>,
}

impl Sources {
    pub fn new() -> Sources {
        Sources {
            sources: BTreeMap::new(),
        }
    }
    pub fn has_source(&self, name: &str) -> bool {
        self.sources.contains_key(name)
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
                    offline: None,
                },
            );
            Ok(())
        } else {
            // if found:
            //  - return error.
            Err(SourcesError::Duplicate(name.to_string()))
        }
    }
    pub fn remove_source(&mut self, name: &str) -> Result<(), SourcesError> {
        if self.has_source(name) {
            let val = self.sources.remove(name);
            if val.is_none() {
                return Err(SourcesError::NotFound(format!(
                    "Nothing to remove at {}",
                    name
                )));
            }
            Ok(())
        } else {
            Err(SourcesError::NotFound(name.to_string()))
        }
    }
    pub fn flag_indexed(&mut self, name: &str) -> Result<(), SourcesError> {
        if self.has_source(name) {
            self.sources.get_mut(name).unwrap().indexed = Some(true);
            Ok(())
        } else {
            Err(SourcesError::NotFound(name.to_string()))
        }
    }
    ///NOTE: Returns copy.
    pub fn get_source(&self, name: &str) -> Result<Source, SourcesError> {
        if self.has_source(name) {
            Ok(self.sources[name].clone())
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
        .truncate(false)
        .open(get_sources_config_file_path().unwrap())?;
    Ok(())
}

//@TODO Better error handling on this whole bloody thing!
fn get_sources_config_file_path() -> io::Result<path::PathBuf> {
    let config_dir = utils::get_dvdoc_config_dir()?;
    Ok(config_dir.join("sources.toml"))
}

fn read_sources_from_string(sources: &str) -> Result<Sources, io::Error> {
    // If empty, return blank sources
    if sources.is_empty() {
        return Ok(Sources::new());
    }
    let sources: Result<Sources, toml::de::Error> = toml::de::from_str(sources);
    if sources.is_err() {
        eprint!("Error reading toml!");
        eprint!("Message: {}", sources.err().unwrap());
        return Err(io::Error::other("Error parsing toml :("));
    }
    Ok(sources.unwrap())
}

/// NOTE: Must have valid source files first!
pub fn read_sources() -> io::Result<Sources> {
    let sources: String = std::fs::read_to_string(get_sources_config_file_path().unwrap())?;
    read_sources_from_string(&sources)
}

pub fn sources_to_str(sources_v: &Sources) -> Result<String, io::Error> {
    Ok(toml::to_string_pretty(sources_v).unwrap())
}
pub fn write_sources(sources_v: &Sources) -> io::Result<()> {
    println!("Writing '{}'", sources_to_str(sources_v)?);
    fs::write(get_sources_config_file_path()?, sources_to_str(sources_v)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn source_src_type_works() {
        assert!(
            Source {
                url: Url::from_str("http://www.google.com").unwrap(),
                indexed: None,
                offline: None
            }
            .src_type()
                == SourceType::Website
        );
        assert!(
            Source {
                url: Url::from_str("https://www.google.com").unwrap(),
                indexed: None,
                offline: None
            }
            .src_type()
                == SourceType::Website
        );
        assert!(
            Source {
                url: Url::from_str("file://usr/share/doc").unwrap(),
                indexed: None,
                offline: None
            }
            .src_type()
                == SourceType::Directory
        );
        assert!(
            Source {
                url: Url::from_str("ipfs://usr/share/doc").unwrap(),
                indexed: None,
                offline: None
            }
            .src_type()
                == SourceType::Undefined
        );
        assert!(
            Source {
                url: Url::from_str("files://usr/share/doc").unwrap(),
                indexed: None,
                offline: None
            }
            .src_type()
                == SourceType::Undefined
        );
        assert!(
            Source {
                url: Url::from_str("dirs://usr/share/doc").unwrap(),
                indexed: None,
                offline: None
            }
            .src_type()
                == SourceType::Undefined
        );
        assert!(
            Source {
                url: Url::from_str("h:/usr/share/doc").unwrap(),
                indexed: None,
                offline: None
            }
            .src_type()
                == SourceType::Undefined
        );
    }

    #[test]
    fn it_adds_source() {
        let mut sources = Sources::new();
        sources
            .add_source(
                "rust".to_string(),
                "https://doc.rust-lang.org".parse().unwrap(),
            )
            .unwrap();
        sources
            .add_source("qt".to_string(), "https://doc.qt.io/qt-6/".parse().unwrap())
            .unwrap();
        sources
            .add_source(
                "tantivy".to_string(),
                "https://docs.rs/tantivy/0.13.3/tantivy/".parse().unwrap(),
            )
            .unwrap();

        assert!(sources.has_source("rust"));
        assert!(sources.has_source("tantivy"));
        assert!(sources.has_source("qt"));
    }
    #[test]
    fn it_indexes_source() {
        let mut sources = Sources::new();
        sources
            .add_source(
                "rust".to_string(),
                "https://doc.rust-lang.org".parse().unwrap(),
            )
            .unwrap();
        sources
            .add_source("qt".to_string(), "https://doc.qt.io/qt-6/".parse().unwrap())
            .unwrap();
        sources
            .add_source(
                "tantivy".to_string(),
                "https://docs.rs/tantivy/0.13.3/tantivy/".parse().unwrap(),
            )
            .unwrap();

        assert!(sources.flag_indexed("qt").is_ok());

        assert!(sources.get_source("qt").unwrap().indexed == Some(true));
    }
    #[test]
    fn it_fails_on_duplicate_source() {
        let mut sources = Sources::new();
        sources
            .add_source(
                "rust".to_string(),
                "https://doc.rust-lang.org".parse().unwrap(),
            )
            .unwrap();
        sources
            .add_source("qt".to_string(), "https://doc.qt.io/qt-6/".parse().unwrap())
            .unwrap();
        assert!(
            sources
                .add_source("qt".to_string(), "https://doc.qt.io/qt-6/".parse().unwrap())
                .is_err()
        );
        // Should fail on duplicate name, even if url is different
        assert!(
            sources
                .add_source("qt".to_string(), "https://www.example.com".parse().unwrap())
                .is_err()
        );
    }
    #[test]
    fn it_reads_sources() {
        let sources = read_sources_from_string(
            "\
[sources.qt]
url = \"https://doc.qt.io/qt-6/\"
indexed = true
[sources.spider]
url = \"https://docs.rs/spider/2.54.9/spider/\"",
        );
        assert!(sources.is_ok());
        let sources = sources.unwrap();
        assert!(sources.has_source("qt"));
        assert!(sources.get_source("qt").is_ok());
        assert!(sources.get_source("qt").unwrap().indexed == Some(true));
        assert!(sources.has_source("spider"));
        assert!(sources.get_source("spider").is_ok());
        assert!(sources.get_source("spider").unwrap().indexed == None);
    }
    #[test]
    fn it_reads_sources_with_err_when_duplicate_source() {
        let sources = read_sources_from_string(
            "\
[sources.qt]
url = \"https://doc.qt.io/qt-6/\"
indexed = true
[sources.spider]
url = \"https://docs.rs/spider/2.54.9/spider/\",
[sources.spider]
url = \"https://docs.rs/spider/2.54.9/spider/\"",
        );
        assert!(sources.is_err());
    }
    #[test]
    fn it_removes_source() {
        let mut sources = read_sources_from_string(
            "\
[sources.qt]
url = \"https://doc.qt.io/qt-6/\"
indexed = true
[sources.spider]
url = \"https://docs.rs/spider/2.54.9/spider/\"",
        )
        .unwrap();
        println!("{}", sources_to_str(&sources).unwrap());
        assert!(sources.has_source("qt"));
        assert!(sources.remove_source("qt").is_ok());

        assert!(!sources.has_source("qt"));

        assert_eq!(
            sources_to_str(&sources).unwrap(),
            "\
[sources.spider]
url = \"https://docs.rs/spider/2.54.9/spider/\"\n"
        )
    }
}
