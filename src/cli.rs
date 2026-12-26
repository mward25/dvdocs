use std::{ffi::OsStr, str::FromStr};

use clap_complete::CompletionCandidate;
use comfy_table::Table;
use inquire::Confirm;
use rmcp::ServiceExt;
use serde::Serialize;
use url::Url;

use crate::{
    cloner,
    config::{self, sources},
    index::{self, get_page_url, list_source_index},
    mcp,
    server::{self, detect_running},
    wikify::{self, get_wiki_path, get_wiki_path_for_name},
};

pub fn source_completions(current: &OsStr) -> Vec<CompletionCandidate> {
    let sources_list = config::sources::read_sources();
    // Nothing to return
    if sources_list.is_err() {
        return Vec::new();
    }
    sources_list
        .unwrap()
        .sources
        .keys()
        .filter(|n| -> bool { n.starts_with(current.to_string_lossy().as_ref()) })
        .map(CompletionCandidate::new)
        .collect()
}
pub fn source_completions_offline(current: &OsStr) -> Vec<CompletionCandidate> {
    let sources_list = config::sources::read_sources();
    // Nothing to return
    if sources_list.is_err() {
        return Vec::new();
    }
    let sources_list = sources_list.unwrap();
    sources_list
        .sources
        .keys()
        .filter(|n| -> bool {
            sources_list.sources[&n.to_string()].is_offline()
                && n.starts_with(current.to_string_lossy().as_ref())
        })
        .map(CompletionCandidate::new)
        .collect()
}

pub fn add_source(
    url: &Option<String>,
    name: &Option<String>,
) -> Result<(), Box<dyn std::error::Error + 'static>> {
    if url.is_none() {
        //@TODO Better error type
        return Err("Error! URL cannot be none!".into());
    }
    let mut url = url.clone().unwrap();
    if !url.contains(":") {
        url = "file://".to_string() + url.as_str();
    }
    let mut sources_list = config::sources::read_sources()?;
    let source_name = name.clone().unwrap_or_else(|| url.clone());
    sources_list.add_source(source_name, Url::from_str(&url).unwrap())?;
    sources::write_sources(&sources_list)?;
    Ok(())
}

pub fn open_source(
    name: &str,
    page: &Option<u32>,
    online: bool,
) -> Result<(), Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    let source = sources_list.get_source(name)?;
    let _: () = match page {
        Some(page) => {
            index::open_page(name, page, &source, !online)?;
        }
        None => {
            index::open_source(name, &source, !online)?;
        }
    };
    Ok(())
}
pub async fn index_source(
    name: &Option<String>,
) -> Result<(), Box<dyn std::error::Error + 'static>> {
    index_source_custom_logger(name, |name_arg, url_arg| {
        log::info!("Indexing {name_arg}: {url_arg}");
    })
    .await
}

pub async fn index_source_custom_logger(
    name: &Option<String>,
    logger: impl Fn(&str, &str),
) -> Result<(), Box<dyn std::error::Error>> {
    if name.is_none() {
        //@TODO Maybe have index without any args re-index.
        return Err("Name not specified!".into());
    }
    let name = name.clone().unwrap();
    let mut sources_list = config::sources::read_sources()?;
    let source = sources_list.get_source(&name)?;
    index::index_source(name.clone(), source.url, logger).await?;
    sources_list.flag_indexed(&name)?;
    sources::write_sources(&sources_list)?;
    Ok(())
}

pub fn search(
    name: &Option<String>,
    query: &str,
    json: bool,
    limit: &Option<u32>,
) -> Result<(), Box<dyn std::error::Error + 'static>> {
    let limit = limit.unwrap_or(20);
    let sources_list = config::sources::read_sources()?;
    let _: () = if name.is_some() {
        // Verify the source exists
        let _ = sources_list.get_source(&name.clone().unwrap())?;
        if json {
            index::search_source_json_output(&Some(name.to_owned().unwrap()), query, limit)?;
        } else {
            index::search_source_table_output(&Some(name.to_owned().unwrap()), query, limit)?;
        }
    } else {
        if json {
            index::search_source_json_output(&None, query, limit)?;
        } else {
            index::search_source_table_output(&None, query, limit)?;
        }
    };
    Ok(())
}
pub fn list_sources_table() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    let mut table = Table::new();
    table.set_header(vec!["Source", "URL", "Indexed", "Cloned"]);
    for (name, source) in sources_list.sources {
        table.add_row(vec![
            name,
            source.url.to_string(),
            source.indexed_str().to_string(),
            source.offline_str().to_string(),
        ]);
    }
    println!("{table}");
    Ok(())
}
pub fn list_sources_json() -> Result<(), Box<dyn std::error::Error + 'static>> {
    println!("{}", sources_as_json()?);
    Ok(())
}

pub fn sources_as_json() -> Result<String, Box<dyn std::error::Error + 'static>> {
    #[derive(Serialize)]
    struct SourceJson {
        source: String,
        url: String,
        indexed: bool,
        cloned: bool,
    }
    let sources_list = config::sources::read_sources()?;
    let mut json: Vec<SourceJson> = Vec::new();
    for (name, source) in sources_list.sources {
        json.push(SourceJson {
            source: name,
            url: source.url.to_string(),
            indexed: source.is_indexed(),
            cloned: source.is_offline(),
        });
    }
    Ok(serde_json::json!(json).to_string())
}
pub fn list_sources(json: bool) -> Result<(), Box<dyn std::error::Error + 'static>> {
    if json {
        list_sources_json()
    } else {
        list_sources_table()
    }
}
pub fn list_pages(name: &str, json: bool) -> Result<(), Box<dyn std::error::Error + 'static>> {
    let source_index = get_source_pages(name)?;
    if json {
        println!("{}", serde_json::json!(source_index));
    } else {
        let mut table = Table::new();
        table.set_header(vec!["Page Index", "Source", "Title", "Url", "Score"]);
        for page in source_index {
            table.add_row(vec![
                page.page_index.to_string(),
                page.source,
                page.title,
                page.url.to_string(),
                page.score.to_string(),
            ]);
        }
        println!("{table}");
    }
    Ok(())
}

pub fn get_source_pages(
    name: &str,
) -> Result<Vec<index::SourceIndex>, Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    if !sources_list.has_source(name) {
        return Err(format!("No source found '{name}'").into());
    }
    let mut source_index = list_source_index(name, Some(8096))?;
    source_index.sort_unstable_by_key(|k| k.page_index);
    Ok(source_index)
}
pub async fn clone_source(name: &str) -> Result<(), Box<dyn std::error::Error + 'static>> {
    let mut sources_list = config::sources::read_sources()?;
    if !sources_list.has_source(name) {
        return Err(format!("No source found '{name}'").into());
    }
    let source = sources_list.get_source(name)?;
    log::info!("Cloning {name}. This may take some time");
    cloner::clone_source(name, &source.url).await?;
    log::info!("Successfully cloned {name}.");
    // Update config
    sources_list
        .sources
        .get_mut(name)
        .expect("Checked with has_source, so get_mut should return true.")
        .offline = Some(true);
    sources::write_sources(&sources_list)?;
    Ok(())
}
pub fn server_up() -> Result<(), Box<dyn std::error::Error + 'static>> {
    if !detect_running() {
        log::info!("Serving on '{}'", server::default_server_url());
    } else {
        log::info!("Server already started. Ignored.");
    }
    server::server_up()?;
    Ok(())
}
pub fn server_down() -> Result<(), Box<dyn std::error::Error + 'static>> {
    server::server_down()
}

pub async fn server_start() {
    server::start().await;
}
pub async fn reindex(mandatory: bool) -> Result<(), Box<dyn std::error::Error + 'static>> {
    if mandatory {
        index::reindex().await?;
    } else {
        if index::reindex_schema_if_needed().await? {
            log::info!("Re-indexing needed!");
        } else {
            log::info!("Skipped re-indexing, not needed.");
        }
    }
    Ok(())
}

pub async fn prompt_reindex_if_needed(
    skip_prompts: bool,
) -> Result<(), Box<dyn std::error::Error + 'static>> {
    if !skip_prompts && index::needs_reindex()? {
        // eprintln!("Schema changed since last version. Would you like to reindex now? (it may take some time) [y/N]");
        match Confirm::new("Schema changed since last version.\nWould you like to reindex now? (it may take some time)")
            .with_default(false)
            .prompt() {
                Ok(true) => {
                    index::reindex_schema_if_needed().await?;
                },
                Ok(false) => {
                    //Skip
                },
                Err(_) => {
                    return Err("Invalid response".into());
                },
            }
    }
    Ok(())
}
pub fn wikify(name: &String) -> Result<(), Box<dyn std::error::Error + 'static>> {
    wikify::wikify_source(name)?;
    Ok(())
}
pub fn wiki_dir(name: &Option<String>) -> Result<(), Box<dyn std::error::Error + 'static>> {
    match name {
        Some(name) => {
            println!("{}", get_wiki_path_for_name(name)?.to_string_lossy());
        }
        None => {
            println!("{}", get_wiki_path()?.to_string_lossy());
        }
    }
    Ok(())
}
pub fn render(name: &str, page: u32) -> Result<(), Box<dyn std::error::Error + 'static>> {
    println!("{}", render_source_to_str(name, page)?);

    Ok(())
}

pub fn render_source_to_str(
    name: &str,
    page: u32,
) -> Result<String, Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    let source = sources_list.get_source(name)?;
    if source.is_offline() {
        server_up()?;
    }
    let page_url = index::get_page_url(name, &page, &source, source.is_offline())?;
    let body: String = ureq::get(page_url.clone())
        .call()?
        .body_mut()
        .read_to_string()?;
    let body = readable_rs::extract(&body, &page_url, readable_rs::ExtractOptions::default())
        .content
        .unwrap()
        .to_string();
    let body = wikify::wikify_html(body)?;
    Ok(body)
}

pub async fn start_mcp() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let service = mcp::DvdocMcp.serve(rmcp::transport::stdio()).await?;
    service.waiting().await?;
    Ok(())
}

pub fn offline_url(
    name: &Option<String>,
    page: &Option<u32>,
) -> Result<(), Box<dyn std::error::Error + 'static>> {
    if name.is_none() {
        println!("{}", server::default_server_url());
        return Ok(());
    }
    // I know this is probably unnecessary, but it's so little performance loss for this one
    // function, I have trouble justifying the troubleshooting time it'll take to figure out not
    // having the clone.
    let name = name.clone().unwrap();

    let sources_list = config::sources::read_sources()?;
    let source = sources_list.get_source(name.as_str())?;

    if !source.is_offline() {
        return Err("Source is not available offline".into());
    }
    if page.is_none() {
        println!(
            "{}",
            index::convert_to_offline_url(&name, &source.url, &None)?
        );
        return Ok(());
    }

    println!("{}", get_page_url(&name, &page.unwrap(), &source, true)?);

    Ok(())
}

pub fn unindex(name: &String) -> Result<(), Box<dyn std::error::Error + 'static>> {
    let mut sources_list = config::sources::read_sources()?;
    // Verify source exists
    let _ = sources_list.get_source(name.as_str())?;
    index::unindex_source(name)?;
    sources_list.sources.get_mut(name).unwrap().indexed = Some(false);
    sources::write_sources(&sources_list)?;
    Ok(())
}

pub fn unclone(name: &String) -> Result<(), Box<dyn std::error::Error + 'static>> {
    cloner::unclone_source(name)?;
    let mut sources_list = config::sources::read_sources()?;
    // Verify source exists
    let _ = sources_list.get_source(name.as_str())?;
    index::unindex_source(name)?;
    sources_list.sources.get_mut(name).unwrap().offline = Some(false);
    sources::write_sources(&sources_list)?;

    Ok(())
}
pub fn unwikify(name: &String) -> Result<(), Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    // Verify source exists
    let _ = sources_list.get_source(name.as_str())?;
    wikify::unwikify_source(name)?;
    Ok(())
}
pub fn remove_source(name: &String) -> Result<(), Box<dyn std::error::Error + 'static>> {
    let mut sources_list = config::sources::read_sources()?;
    // Verify source exists
    let _ = sources_list.get_source(name.as_str())?;

    index::unindex_source(name)?;
    cloner::unclone_source(name)?;
    wikify::unwikify_source(name)?;
    sources_list.remove_source(name)?;
    sources::write_sources(&sources_list)?;
    Ok(())
}

pub async fn reclone() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let sources_list = config::sources::read_sources()?;
    for (name, source) in sources_list.sources {
        if source.is_offline() {
            clone_source(&name).await?;
        }
    }
    Ok(())
}
pub async fn refresh() -> Result<(), Box<dyn std::error::Error + 'static>> {
    reindex(true).await?;
    reclone().await?;
    Ok(())
}
