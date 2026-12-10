use std::{
    fs,
    io::{self, Read},
    path::PathBuf,
};

use readable_rs::ExtractOptions;
use tantivy::{
    doc,
    schema::{Field, STORED, Schema, TEXT},
};
use url::Url;

use glob::{GlobError, glob};

use crate::config::utils::get_dvdocs_cache_dir;

#[derive(thiserror::Error, Debug)]
pub enum IndexError {
    #[error("Unkown: {0}")]
    UnkownErr(String),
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

struct IndexSchema {
    schema: Schema,
    source: Field,
    url: Field,
    title: Field,
    body: Field,
}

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

    let mut schema_builder = Schema::builder();
    let source = schema_builder.add_text_field("source", TEXT | STORED);
    let url = schema_builder.add_text_field("url", TEXT | STORED);
    let title = schema_builder.add_text_field("title", TEXT | STORED);
    let body = schema_builder.add_text_field("body", TEXT);
    let schema = schema_builder.build();

    //@TODO Make sure we only make an index if one is not already there.
    let tantivy_dir = tantivy::directory::MmapDirectory::open(index_path)?;
    let index = tantivy::Index::open_or_create(tantivy_dir, schema.clone())?;
    let mut index_writer: tantivy::IndexWriter = index.writer(100_000_000)?;
    // let mut to_clean: Vec<tantivy::DocId>;
    if source_url.scheme() == "file" {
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
                        body => body_contents
                    ))?;
                }
                Err(err) => {
                    return Err(IndexError::UnkownErr(err.to_string()));
                }
            }
        }
        index_writer.commit()?;
    } else if source_url.scheme() == "http" || source_url.scheme() == "https" {
        // Crawl website
    }
    Ok(())
}
