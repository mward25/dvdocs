use std::{
    fs,
    io::{self, Read},
    path::PathBuf,
};

use readable_rs::ExtractOptions;
use spider::{compact_str::CompactString, tokio};
use tantivy::{
    ReloadPolicy, TantivyDocument,
    collector::TopDocs,
    doc,
    query::{BooleanQuery, Occur, TermQuery},
    schema::{Field, IndexRecordOption, STORED, STRING, Schema, TEXT, Value},
};
use url::Url;

use glob::{GlobError, glob};

use crate::config::{sources::Source, utils::get_dvdocs_cache_dir};

#[derive(thiserror::Error, Debug)]
pub enum IndexError {
    #[error("Unkown: {0}")]
    UnkownErr(String),
    #[error("No Pages Found: {0}")]
    NoPages(String),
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
}

// impl std::fmt::Display for IndexError {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             IndexError::UnkownErr(n) => write!(f, "Err not handled '{n}'!"),
//         }
//     }
// }
// impl std::error::Error for IndexError {}

// struct IndexSchema {
//     schema: Schema,
//     source: Field,
//     url: Field,
//     title: Field,
//     body: Field,
// }

// fn get_schema() -> IndexSchema {
//     let mut schema_builder = Schema::builder();
//     let source = schema_builder.add_text_field("source", TEXT | STORED);
//     let url = schema_builder.add_text_field("url", TEXT | STORED);
//     let title = schema_builder.add_text_field("title", TEXT | STORED);
//     let body = schema_builder.add_text_field("body", TEXT);
//     let schema = schema_builder.build();
//
//     IndexSchema {
//         schema: schema,
//         source: source,
//         url: url,
//         title: title,
//         body: body
//     }
// }

fn ensure_index_path(name: &String) -> Result<(), io::Error> {
    let index_path = get_index_path(name)?;
    let _ = fs::create_dir_all(index_path)?;
    Ok(())
}
fn get_index_path(name: &String) -> io::Result<PathBuf> {
    let cache_path = get_dvdocs_cache_dir()?;
    let cache_path = cache_path.join("index");
    Ok(cache_path)
}

pub fn index_source(name: String, source_url: Url) -> Result<(), IndexError> {
    // I know the clone here is dumb, eventually, a const reference can be used. But not
    // today :D
    ensure_index_path(&name)?;
    let index_path = get_index_path(&name)?;

    let (source, url, title, page_index, body, schema) = make_scheme();

    //@TODO Make sure we only make an index if one is not already there.
    let tantivy_dir = get_tantivy_dir(index_path)?;
    let index = open_tantivy(schema, tantivy_dir)?;
    let mut index_writer: tantivy::IndexWriter = index.writer(100_000_000)?;
    // let mut to_clean: Vec<tantivy::DocId>;
    if source_url.scheme() == "file" {
        let mut page_count = 0;
        // Walk directory at file
        for entry in glob((source_url.path().to_string() + "/**/*.html").as_str())
            .expect("Failed to read glob pattern")
        {
            match entry {
                Ok(path) => {
                    println!("Indexing '{}'", path.display());
                    let path_str = path.clone().into_string().expect("Path should convert");
                    let file_string = fs::read_to_string(path)?;
                    let product = readable_rs::extract(
                        &file_string,
                        source_url.as_str(),
                        ExtractOptions::default(),
                    );
                    let body_contents = html2text::from_read(file_string.as_bytes(), 50)?;
                    // Remove old src
                    index_writer
                        .delete_term(tantivy::Term::from_field_text(url, path_str.as_str()));
                    index_writer.add_document(doc!(
                        source => name,
                        url => path_str,
                        title => product.title,
                        body => body_contents,
                        page_index => page_count.to_string(),
                    ))?;
                    page_count += 1;
                }
                Err(err) => {
                    return Err(IndexError::UnkownErr(err.to_string()));
                }
            }
        }
        index_writer.commit()?;
    } else if source_url.scheme() == "http" || source_url.scheme() == "https" {
        // Crawl website and index pages as they arrive
        let mut website = spider::website::Website::new(&source_url.to_string());
        let host = source_url.host_str().unwrap_or("");
        let path = source_url.path();
        let pattern = format!("^.*{}{}.*$", regex::escape(host), regex::escape(path));
        println!("Pattern: {}", pattern);
        website
            .configuration
            .with_whitelist_url(Some(vec![CompactString::from(pattern)]));
        // website.configuration.with_depth(32);
        // website.configuration.with_limit(10_000);
        // website.configuration.with_respect_robots_txt(false);
        let mut rx = website.subscribe(10_000);

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        rt.block_on(async {
            // Run the crawl in the background so rx can drain pages as they are produced
            let crawl = tokio::spawn(async move { website.crawl().await });

            let mut page_count = 0;
            loop {
                match rx.recv().await {
                    Ok(page) => {
                        let page_url = page.get_url();
                        let html = page.get_html();
                        let product = readable_rs::extract(
                            &html,
                            source_url.as_str(),
                            ExtractOptions::default(),
                        );
                        let body_contents = html2text::from_read(html.as_bytes(), 50)?;
                        index_writer.delete_term(tantivy::Term::from_field_text(url, page_url));
                        index_writer.add_document(doc!(
                            source => name.clone(),
                            url => page_url,
                            title => product.title,
                            body => body_contents,
                            page_index => page_count.to_string(),
                        ))?;
                        eprintln!("Indexed {}, {}", name, page_url);
                        page_count += 1;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        eprintln!("Warning: lagged behind by {} pages", n);
                        continue;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                        eprintln!("Channel closed, crawl finished.");
                        break;
                    }
                }
            }

            // Ensure the crawl has fully finished before committing
            crawl
                .await
                .map_err(|e| IndexError::UnkownErr(e.to_string()))?;
            index_writer.commit()?;
            Ok::<(), IndexError>(())
        })?;
    }
    Ok(())
}

fn open_tantivy(
    schema: Schema,
    tantivy_dir: tantivy::directory::MmapDirectory,
) -> Result<tantivy::Index, IndexError> {
    let index = tantivy::Index::open_or_create(tantivy_dir, schema.clone())?;
    Ok(index)
}

fn get_tantivy_dir(index_path: PathBuf) -> Result<tantivy::directory::MmapDirectory, IndexError> {
    let tantivy_dir = tantivy::directory::MmapDirectory::open(index_path)?;
    Ok(tantivy_dir)
}

fn make_scheme() -> (Field, Field, Field, Field, Field, Schema) {
    let mut schema_builder = Schema::builder();
    let source = schema_builder.add_text_field("source", STRING | STORED);
    let url = schema_builder.add_text_field("url", STRING | STORED);
    let title = schema_builder.add_text_field("title", TEXT | STORED);
    let page_index = schema_builder.add_text_field("page_index", STRING | STORED);
    let body = schema_builder.add_text_field("body", TEXT);
    let schema = schema_builder.build();
    (source, url, title, page_index, body, schema)
}
pub fn open_source(source: &Source) -> Result<(), IndexError> {
    match open::that(source.url.to_string()) {
        Ok(it) => return Ok(it),
        Err(err) => return Err(IndexError::UnkownErr(err.to_string())),
    };
}

pub fn open_page(source: &Source, name: &String, page: &u32) -> Result<(), IndexError> {
    ensure_index_path(name)?;
    let index_path = get_index_path(&name)?;
    let (source, url, title, page_index, body, schema) = make_scheme();
    let tantivy_dir = get_tantivy_dir(index_path)?;
    let index = open_tantivy(schema, tantivy_dir)?;

    let reader = index
        .reader_builder()
        .reload_policy(ReloadPolicy::OnCommitWithDelay)
        .try_into()?;
    let searcher = reader.searcher();

    let page_term = tantivy::Term::from_field_text(page_index, &page.to_string());
    let page_query = TermQuery::new(page_term, IndexRecordOption::Basic);
    let source_term = tantivy::Term::from_field_text(source, &name);
    let source_query = TermQuery::new(source_term, IndexRecordOption::Basic);

    let query = BooleanQuery::new(vec![
        (Occur::Must, Box::new(page_query)),
        (Occur::Must, Box::new(source_query)),
    ]);

    let top_doc = searcher.search(&query, &TopDocs::with_limit(1).order_by_score())?;
    for (_score, doc_address) in top_doc {
        let doc: TantivyDocument = searcher.doc(doc_address)?;
        let new_url: &str = doc
            .get_first(url)
            .and_then(|v| v.as_str())
            .ok_or_else(|| IndexError::UnkownErr("No URL Found!".into()))?;
        match open::that(new_url) {
            Ok(it) => return Ok(it),
            Err(err) => return Err(IndexError::UnkownErr(err.to_string())),
        }
    }

    Ok(())
}
