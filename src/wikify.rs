use std::{fs, io, path::PathBuf};

use url::Url;

use crate::{cloner, config::utils::get_dvdocs_data_dir};

#[derive(thiserror::Error, Debug)]
pub enum WikifyError {
    #[error("Unknown: {0}")]
    _UnknownErr(String),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    GlobError(#[from] glob::GlobError),
}

// pub fn ensure_wiki_dir();
pub fn _ensure_wiki_path() -> Result<(), io::Error> {
    fs::create_dir_all(get_wiki_path()?)?;
    Ok(())
}
pub fn get_wiki_path() -> io::Result<PathBuf> {
    Ok(get_dvdocs_data_dir()?.join("wiki"))
}
pub fn ensure_wiki_path_for_name(name: &String) -> Result<(), io::Error> {
    fs::create_dir_all(get_wiki_path_for_name(name)?)?;
    Ok(())
}
pub fn get_wiki_path_for_name(name: &String) -> io::Result<PathBuf> {
    Ok(get_wiki_path()?.join(name))
}
pub fn wikify_source(name: &String) -> Result<(), WikifyError> {
    ensure_wiki_path_for_name(name)?;
    let wiki_dir = get_wiki_path_for_name(name)?;
    let cloned_dir = cloner::get_cloner_path_for_name(name)?;
    // get source wiki dir
    // get source cloned dir

    for entry in glob::glob(
        (cloned_dir.into_string().expect("should be valid string") + "/**/*.html").as_str(),
    )
    .expect("Failed to read glob")
    {
        //    Create mirror html file in wiki dir.
        let entry = entry?;
        let entry_str = entry.clone().into_string().unwrap();
        let entry_extras = entry_str.trim_start_matches(
            &cloner::get_cloner_path()?
                .into_string()
                .expect("Path should be valid utf-8"),
        );
        log::info!("Converting {entry_extras}");
        let file_str = readable_rs::extract(
            &fs::read_to_string(&entry)?,
            entry.to_str().unwrap(),
            readable_rs::ExtractOptions::default(),
        )
        .content
        .unwrap()
        .to_string();
        let md_str = htmd::convert(file_str)?;
        let url =
            Url::from_file_path(format!("{}{}", wiki_dir.to_str().unwrap(), entry_extras)).unwrap();
        let htmlfile_path = url.path_segments().map(|c| c.collect::<Vec<_>>()).unwrap();
        let mut dir_path = htmlfile_path.clone();

        // Pops dir path, so it's name is only really accurate after this point :D
        let file = dir_path.pop().unwrap();

        let mut markdown_path = dir_path.clone();
        let markdown_last_segment = format!("{}.md", file.trim_end_matches(".html"));
        markdown_path.push(&markdown_last_segment);
        let mut markdown_str = String::new();
        for path in markdown_path {
            markdown_str += "/";
            markdown_str += path;
        }
        let mut dir_path_str = String::new();
        for path in dir_path {
            dir_path_str += "/";
            dir_path_str += path;
        }

        log::info!("Creating dir {dir_path_str}");
        fs::create_dir_all(dir_path_str)?;
        log::info!("Writing file {markdown_str}");
        fs::write(markdown_str, md_str)?;
    }
    // For each html file in cloned dir
    // EndFor
    Ok(())
}
