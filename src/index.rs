use std::{
    fs,
    io::{self, Read},
    num::ParseIntError,
    path::PathBuf,
    str::FromStr,
};

use comfy_table::Table;
use readable_rs::ExtractOptions;
use serde::Serialize;
use spider::compact_str::CompactString;
use tantivy::{
    ReloadPolicy, TantivyDocument, Term,
    collector::TopDocs,
    query::{BooleanQuery, Occur, QueryParser, QueryParserError, TermQuery},
    schema::{Field, IndexRecordOption, STORED, STRING, Schema, TEXT, Value},
};
use url::Url;

use glob::{GlobError, glob};

use crate::{
    cli,
    config::{self, sources::Source, utils::get_dvdocs_cache_dir},
    index::{IndexError::UnknownErr, IndexSchemaVersion::InitialVersion},
    server::default_server_url,
    util::website_specific_config,
};

#[derive(thiserror::Error, Debug)]
pub enum IndexError {
    #[error("Unknown: {0}")]
    UnknownErr(String),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    TantivyError(#[from] tantivy::TantivyError),
    #[error(transparent)]
    GlobError(#[from] GlobError),
    #[error(transparent)]
    HtmlToTextErr(#[from] html2text::Error),
    #[error(transparent)]
    TantivyOpenDirectoryError(#[from] tantivy::directory::error::OpenDirectoryError),
    #[error(transparent)]
    TantivyQueryParserError(#[from] QueryParserError),
    #[error(transparent)]
    UrlParseError(#[from] url::ParseError),
    #[error(transparent)]
    IndexSchemaVersionError(#[from] IndexSchemaVersionError),
}

fn ensure_index_path() -> Result<(), io::Error> {
    let index_path = get_index_path()?;
    fs::create_dir_all(index_path)?;
    Ok(())
}
fn get_index_path() -> io::Result<PathBuf> {
    let cache_path = get_dvdocs_cache_dir()?;
    let cache_path = cache_path.join("index");
    Ok(cache_path)
}

#[derive(thiserror::Error, Debug)]
pub enum IndexSchemaVersionError {
    #[error("Could not convert {0} to IndexSchemaVersion")]
    ConversionError(u8),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    IntParseError(#[from] ParseIntError),
}
#[derive(PartialEq)]
enum IndexSchemaVersion {
    InitialVersion,
    DisableRedirectPages,
}

impl IndexSchemaVersion {
    fn from_u8(value: u8) -> Result<IndexSchemaVersion, IndexSchemaVersionError> {
        if value == 0 {
            Ok(IndexSchemaVersion::InitialVersion)
        } else if value == 1 {
            Ok(IndexSchemaVersion::DisableRedirectPages)
        } else {
            Err(IndexSchemaVersionError::ConversionError(value))
        }
    }
    fn to_u8(&self) -> u8 {
        match &self {
            InitialVersion => 0,
            IndexSchemaVersion::DisableRedirectPages => 1,
        }
    }
}
fn get_index_scheme_version_path() -> Result<PathBuf, io::Error> {
    Ok(get_dvdocs_cache_dir()?.join("index_version"))
}
fn get_index_scheme_version() -> Result<IndexSchemaVersion, IndexSchemaVersionError> {
    ensure_index_path()?;
    let schema_path = get_index_scheme_version_path()?;
    if !fs::exists(schema_path.clone().into_string().unwrap()).expect("Should be a valid path") {
        Ok(IndexSchemaVersion::InitialVersion)
    } else {
        let mut file = fs::File::open(schema_path).expect("Should exist");
        let mut file_contents: String = String::new();
        file.read_to_string(&mut file_contents)?;
        let version = u8::from_str(&file_contents)?;
        Ok(IndexSchemaVersion::from_u8(version)?)
    }
}

fn write_new_index_version() -> Result<(), IndexSchemaVersionError> {
    ensure_index_path()?;
    fs::write(
        get_index_scheme_version_path()?,
        IndexSchemaVersion::DisableRedirectPages.to_u8().to_string(),
    )?;
    Ok(())
}

pub async fn reindex() -> Result<(), IndexError> {
    let sources_list = config::sources::read_sources()?;
    let index_dir = get_index_path()?;
    // Remove existing index
    log::info!("Removing existing index");
    fs::remove_dir_all(index_dir)?;
    for (name, source) in sources_list.sources {
        // NOTE: One at a time is done here as I don't want to violate
        // ROBOTS.txt if the user has more than one indexed source from
        // the same website.
        index_source(name, source.url, |name, source| {
            log::info!("Reindexing {name}: {source}");
        })
        .await?;
    }
    write_new_index_version()?;

    Ok(())
}
pub async fn reindex_schema_if_needed() -> Result<bool, IndexError> {
    if needs_reindex()? {
        reindex().await?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn needs_reindex() -> Result<bool, IndexError> {
    Ok(get_index_scheme_version()? == IndexSchemaVersion::InitialVersion)
}

fn open_tantivy(
    schema: &Schema,
    tantivy_dir: tantivy::directory::MmapDirectory,
) -> Result<tantivy::Index, IndexError> {
    let index = tantivy::Index::open_or_create(tantivy_dir, schema.clone())?;
    Ok(index)
}

fn get_tantivy_dir(index_path: PathBuf) -> Result<tantivy::directory::MmapDirectory, IndexError> {
    let tantivy_dir = tantivy::directory::MmapDirectory::open(index_path)?;
    Ok(tantivy_dir)
}

pub struct SchemaFields {
    pub source: Field,
    pub url: Field,
    pub title: Field,
    pub page_index: Field,
    pub body: Field,
    pub schema: Schema,
}

fn make_schema() -> SchemaFields {
    let mut schema_builder = Schema::builder();
    let source = schema_builder.add_text_field("source", STRING | STORED);
    let url = schema_builder.add_text_field("url", STRING | STORED);
    let title = schema_builder.add_text_field("title", TEXT | STORED);
    let page_index = schema_builder.add_text_field("page_index", STRING | STORED);
    let body = schema_builder.add_text_field("body", TEXT);
    let schema = schema_builder.build();
    SchemaFields {
        source,
        url,
        title,
        page_index,
        body,
        schema,
    }
}
pub fn open_source(name: &str, source: &Source, offline: bool) -> Result<(), IndexError> {
    let url = if offline {
        source.url.to_string()
    } else {
        convert_to_offline_url(name, &source.url, &None)?
    };
    match open::that(url) {
        Ok(it) => Ok(it),
        Err(err) => Err(IndexError::UnknownErr(err.to_string())),
    }
}
pub fn get_page_url(
    name: &str,
    page: &u32,
    source: &Source,
    offline: bool,
) -> Result<String, IndexError> {
    ensure_index_path()?;
    let index_path = get_index_path()?;
    let fields = make_schema();
    let tantivy_dir = get_tantivy_dir(index_path)?;
    let index = open_tantivy(&fields.schema, tantivy_dir)?;

    let reader = index
        .reader_builder()
        .reload_policy(ReloadPolicy::OnCommitWithDelay)
        .try_into()?;
    let searcher = reader.searcher();

    let page_term = tantivy::Term::from_field_text(fields.page_index, &page.to_string());
    let page_query = TermQuery::new(page_term, IndexRecordOption::Basic);
    let source_term = tantivy::Term::from_field_text(fields.source, name);
    let source_query = TermQuery::new(source_term, IndexRecordOption::Basic);

    let query = BooleanQuery::new(vec![
        (Occur::Must, Box::new(page_query)),
        (Occur::Must, Box::new(source_query)),
    ]);

    let top_doc = searcher.search(&query, &TopDocs::with_limit(1).order_by_score())?;
    if let Some((_score, doc_address)) = top_doc.into_iter().next() {
        let doc: TantivyDocument = searcher.doc(doc_address)?;
        let new_url: &str = doc
            .get_first(fields.url)
            .and_then(|v| v.as_str())
            .ok_or_else(|| IndexError::UnknownErr("No URL Found!".into()))?;
        // Always choose online for sources not cloned.
        if offline && source.is_offline() {
            let url_prefix = match source.src_type() {
                config::sources::SourceType::Website => None,
                config::sources::SourceType::Directory => Some(source.url.path().to_owned()),
                config::sources::SourceType::Undefined => None,
            };
            cli::server_up().expect("Error starting server");
            log::info!("new_url: {new_url}");
            let tmp_url = Url::from_str(new_url).unwrap();
            log::info!("tmp_url: {tmp_url}");
            let new_url = convert_to_offline_url(name, &tmp_url, &url_prefix)?;
            log::info!("new_url(2): {new_url}");
            Ok(new_url)
        } else {
            Ok(new_url.to_owned())
        }
    } else {
        Err(UnknownErr("Err, no doc found by that page.".into()))
    }
}

pub fn open_page(name: &str, page: &u32, source: &Source, offline: bool) -> Result<(), IndexError> {
    ensure_index_path()?;
    match open::that(get_page_url(name, page, source, offline)?) {
        Ok(it) => Ok(it),
        Err(err) => Err(IndexError::UnknownErr(err.to_string())),
    }
}

/// @url_prefix Only included if file url needs to be stripped of source url.
pub fn convert_to_offline_url(
    name: &str,
    url: &Url,
    file_url_prefix: &Option<String>,
) -> Result<String, IndexError> {
    log::info!("{}, {name}, {url}, {}", url.scheme(), url.path());
    let return_url = default_server_url()
        .join("sources/")?
        .join("display/")?
        .join(format!("{name}/").as_str())?;
    if url.scheme() == "file" {
        let file_url_prefix = file_url_prefix.clone().unwrap_or("".to_owned());
        log::info!("file_url_prefix: {}", file_url_prefix);
        let ret = return_url.to_string().trim_start_matches("/").to_owned()
            + url.path().trim_start_matches(&file_url_prefix.clone());
        log::info!("Returning {ret}");
        Ok(ret)
    } else {
        Ok(format!(
            "{}{}",
            return_url.join(format!("{}/", url.domain().unwrap()).as_str())?,
            url.path().trim_start_matches("/")
        ))
    }
}
#[derive(Serialize)]
pub struct SourceIndex {
    pub page_index: u32,
    pub source: String,
    pub title: String,
    pub url: Url,
    pub score: f32,
}
pub fn list_source_index(name: &str, limit: Option<i32>) -> Result<Vec<SourceIndex>, IndexError> {
    ensure_index_path()?;
    let index_path = get_index_path()?;
    let fields = make_schema();
    let tantivy_dir = get_tantivy_dir(index_path)?;
    let index = open_tantivy(&fields.schema, tantivy_dir)?;

    let reader = index
        .reader_builder()
        .reload_policy(ReloadPolicy::OnCommitWithDelay)
        .try_into()?;
    let searcher = reader.searcher();

    let top_docs = searcher.search(
        &TermQuery::new(
            tantivy::Term::from_field_text(fields.source, name),
            IndexRecordOption::Basic,
        ),
        &TopDocs::with_limit(limit.unwrap_or(4096) as usize).order_by_score(),
    )?;
    let indices = fields2vec_index(fields, searcher, top_docs)?;
    Ok(indices)
}

fn fields2vec_index(
    fields: SchemaFields,
    searcher: tantivy::Searcher,
    top_docs: Vec<(f32, tantivy::DocAddress)>,
) -> Result<Vec<SourceIndex>, IndexError> {
    let mut indices: Vec<SourceIndex> = Vec::new();
    for (score, doc_address) in top_docs.iter().rev() {
        let source_index = doc2source_index(score, &fields, &searcher, doc_address)?;

        indices.push(source_index);
    }
    Ok(indices)
}

fn doc2source_index(
    score: &f32,
    fields: &SchemaFields,
    searcher: &tantivy::Searcher,
    doc_address: &tantivy::DocAddress,
) -> Result<SourceIndex, IndexError> {
    ensure_index_path()?;
    let retrieved_doc: TantivyDocument = searcher.doc(*doc_address)?;
    let source = retrieved_doc
        .get_first(fields.source)
        .and_then(|value| value.as_str())
        .ok_or_else(|| IndexError::UnknownErr("Schema is borked! source should be str.".into()))?
        .to_string();
    let url_str = retrieved_doc
        .get_first(fields.url)
        .and_then(|value| value.as_str())
        .ok_or_else(|| IndexError::UnknownErr("Schema is borked! url should be str.".into()))?;
    let url = Url::parse(url_str).map_err(|err| IndexError::UnknownErr(err.to_string()))?;
    let title = retrieved_doc
        .get_first(fields.title)
        .and_then(|value| value.as_str())
        .ok_or_else(|| IndexError::UnknownErr("Schema is borked! title should be str.".into()))?
        .to_string();
    let page_index_str = retrieved_doc
        .get_first(fields.page_index)
        .and_then(|value| value.as_str())
        .ok_or_else(|| {
            IndexError::UnknownErr("Schema is borked! page_index should be str.".into())
        })?;
    let page_index = page_index_str
        .parse::<u32>()
        .map_err(|err| IndexError::UnknownErr(err.to_string()))?;
    let source_index = SourceIndex {
        page_index,
        source,
        title,
        url,
        score: *score,
    };
    Ok(source_index)
}
pub fn search_source_table_output(
    name: &Option<String>,
    query: &str,
    limit: u32,
) -> Result<(), IndexError> {
    let mut table = Table::new();
    table.set_header(vec!["page index", "title", "url", "score", "source"]);
    for source in search_source(name, query, limit)? {
        table.add_row(vec![
            source.page_index.to_string(),
            source.title,
            source.url.to_string(),
            source.score.to_string(),
            source.source.to_string(),
        ]);
    }
    println!("{table}");
    Ok(())
}
pub fn search_source_json_output(
    name: &Option<String>,
    query: &str,
    limit: u32,
) -> Result<(), IndexError> {
    println!("{}", search_source_as_json(name, query, limit)?);
    Ok(())
}

pub fn search_source_as_json(
    name: &Option<String>,
    query: &str,
    limit: u32,
) -> Result<String, IndexError> {
    #[derive(Serialize)]
    struct JsonTmp {
        page_index: u32,
        title: String,
        url: String,
        score: String,
        source: String,
    }
    let mut table: Vec<JsonTmp> = Vec::new();
    for source in search_source(name, query, limit)? {
        table.push(JsonTmp {
            page_index: source.page_index,
            title: source.title,
            url: source.url.to_string(),
            score: source.score.to_string(),
            source: source.source.to_string(),
        });
    }
    Ok(serde_json::json!(table).to_string())
}

pub fn search_source(
    name: &Option<String>,
    query: &str,
    limit: u32,
) -> Result<Vec<SourceIndex>, IndexError> {
    let index_path = get_index_path()?;
    let fields = make_schema();
    let tantivy_dir = get_tantivy_dir(index_path)?;
    let index = open_tantivy(&fields.schema, tantivy_dir)?;
    let reader = index
        .reader_builder()
        .reload_policy(ReloadPolicy::OnCommitWithDelay)
        .try_into()?;
    let searcher = reader.searcher();
    let query_parser = QueryParser::for_index(&index, vec![fields.title, fields.body]);
    let text_query = query_parser.parse_query(query)?;
    let top_docs = if let Some(name) = name {
        let source_term = tantivy::Term::from_field_text(fields.source, name);
        let source_query = TermQuery::new(source_term, IndexRecordOption::Basic);

        let query = BooleanQuery::new(vec![
            (Occur::Must, Box::new(source_query)),
            (Occur::Must, Box::new(text_query)),
        ]);

        searcher.search(
            &query,
            &TopDocs::with_limit(limit as usize).order_by_score(),
        )?
    } else {
        searcher.search(
            &text_query,
            &TopDocs::with_limit(limit as usize).order_by_score(),
        )?
    };
    fields2vec_index(fields, searcher, top_docs)
}

fn index_page(
    name: &str,
    source_url: &Url,
    fields: &SchemaFields,
    index_writer: &tantivy::IndexWriter,
    page_count: i32,
    page_url: &str,
    html: String,
) -> Result<(), IndexError> {
    let product = readable_rs::extract(&html, source_url.as_str(), ExtractOptions::default());
    let body_contents = html2text::from_read(html.as_bytes(), 50)?;
    index_writer.delete_term(tantivy::Term::from_field_text(fields.url, page_url));

    let mut doc = TantivyDocument::default();
    doc.add_field_value(fields.source, name);
    doc.add_field_value(fields.url, page_url);
    doc.add_field_value(fields.title, product.title.as_str());
    doc.add_field_value(fields.body, body_contents.as_str());
    doc.add_field_value(fields.page_index, page_count.to_string().as_str());
    index_writer.add_document(doc)?;

    Ok(())
}

async fn index_website(
    name: String,
    source_url: Url,
    fields: &SchemaFields,
    mut index_writer: tantivy::IndexWriter,
    logger: impl Fn(&str, &str),
) -> Result<(), IndexError> {
    let mut website = spider::website::Website::new(source_url.as_ref());

    website.with_webdriver(Default::default());
    let host = source_url.host_str().unwrap_or("");
    let port = source_url
        .port()
        .map(|p| format!(":{}", p))
        .unwrap_or_default();
    let path = source_url.path();
    let pattern = format!(
        "^.*{}{}{}.*$",
        regex::escape(host),
        regex::escape(&port),
        regex::escape(path)
    );
    website
        .configuration
        .with_whitelist_url(Some(vec![CompactString::from(pattern)]))
        .with_respect_robots_txt(true);
    website = website_specific_config(&source_url, website);
    let mut rx = website.subscribe(0);

    // Run the crawl in the background so rx can drain pages as they are produced
    let crawl = tokio::spawn(async move { website.crawl_smart().await });

    let mut page_count = 0;
    loop {
        match rx.recv().await {
            Ok(page) => {
                if page.status_code.as_u16() == 429 {
                    return Err(IndexError::UnknownErr(
                        "429 Too Many Requests - crawl aborted".into(),
                    ));
                } else if page.final_redirect_destination.is_some() {
                    // Don't process redirects
                    logger("skipping", page.get_url());
                    continue;
                }
                let page_url = page.get_url();
                let html = page.get_html();
                index_page(
                    &name,
                    &source_url,
                    fields,
                    &index_writer,
                    page_count,
                    page_url,
                    html,
                )?;
                logger(&name, page_url);
                page_count += 1;
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                logger("Warning: lagged behind by pages", n.to_string().as_str());
                continue;
            }
            Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                logger("Channel closed, crawl finished.", "");
                break;
            }
        }
    }

    // Ensure the crawl has fully finished before committing
    crawl
        .await
        .map_err(|e| IndexError::UnknownErr(e.to_string()))?;
    index_writer.commit()?;
    Ok(())
}

fn index_directory(
    name: &str,
    source_url: &Url,
    fields: &SchemaFields,
    index_writer: &tantivy::IndexWriter,
    logger: impl Fn(&str, &str),
) -> Result<(), IndexError> {
    let mut page_count = 0;
    let _: () = for entry in glob(
        (format!(
            "{}{}{}",
            source_url.domain().unwrap_or(""),
            source_url.path(),
            "/**/*.html"
        ))
        .as_str(),
    )
    .expect("Failed to read glob pattern")
    {
        match entry {
            Ok(path) => {
                logger(name, &path.to_string_lossy());
                let file_url = Url::from_file_path(&path)
                    .map_err(|_| IndexError::UnknownErr("Invalid file path".into()))?;
                let file_string = fs::read_to_string(path)?;
                index_page(
                    name,
                    source_url,
                    fields,
                    index_writer,
                    page_count,
                    file_url.as_str(),
                    file_string,
                )?;
                page_count += 1;
            }
            Err(err) => {
                return Err(IndexError::UnknownErr(err.to_string()));
            }
        }
    };
    Ok(())
}

pub fn unindex_source(name: &str) -> Result<(), IndexError> {
    let index_path = get_index_path()?;

    let fields = make_schema();

    let tantivy_dir = get_tantivy_dir(index_path)?;
    let index = open_tantivy(&fields.schema, tantivy_dir)?;
    let mut index_writer: tantivy::IndexWriter = index.writer(100_000_000)?;
    let source_name_term = Term::from_field_text(fields.source, name);
    index_writer.delete_term(source_name_term);
    index_writer.commit()?;
    Ok(())
}

pub async fn index_source(
    name: String,
    source_url: Url,
    logger: impl Fn(&str, &str),
) -> Result<(), IndexError> {
    ensure_index_path()?;
    let index_path = get_index_path()?;
    unindex_source(&name)?;

    let fields = make_schema();

    let tantivy_dir = get_tantivy_dir(index_path)?;
    let index = open_tantivy(&fields.schema, tantivy_dir)?;
    let mut index_writer: tantivy::IndexWriter = index.writer(100_000_000)?;
    if source_url.scheme() == "file" {
        index_directory(&name, &source_url, &fields, &index_writer, logger)?;
        index_writer.commit()?;
    } else if source_url.scheme() == "http" || source_url.scheme() == "https" {
        index_website(name, source_url, &fields, index_writer, logger).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::*};

    #[tokio::test]
    async fn test_429_aborts_crawl() {
        let mock_server = MockServer::start().await;

        // Root page with a link to page2
        let root_html = r#"<html><body><a href="/page2">link</a></body></html>"#;
        Mock::given(method("GET"))
            .and(path("/"))
            .respond_with(ResponseTemplate::new(200).set_body_string(root_html))
            .mount(&mock_server)
            .await;

        // page2 returns 429
        Mock::given(method("GET"))
            .and(path("/page2"))
            .respond_with(ResponseTemplate::new(429).set_body_string("Too Many Requests"))
            .mount(&mock_server)
            .await;

        // robots.txt not found (404) is fine — spider treats it as "allow all"

        let temp_dir = tempfile::tempdir().unwrap();
        let fields = make_schema();
        let tantivy_dir = tantivy::directory::MmapDirectory::open(&temp_dir).unwrap();
        let index = tantivy::Index::open_or_create(tantivy_dir, fields.schema.clone()).unwrap();
        let index_writer = index.writer(100_000_000).unwrap();

        let source_url = Url::parse(&mock_server.uri()).unwrap();

        let result = index_website(
            "test-source".to_string(),
            source_url,
            &fields,
            index_writer,
            |_name: &str, _url: &str| {},
        )
        .await;

        assert!(
            result.is_err(),
            "Expected crawl to fail when encountering 429"
        );
        let err_msg = format!("{}", result.unwrap_err());
        assert!(
            err_msg.contains("429"),
            "Expected error message to mention 429, got: {}",
            err_msg
        );
    }
}
