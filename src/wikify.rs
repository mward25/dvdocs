use std::{
    fs, io,
    path::{Path, PathBuf},
};

use htmd::{
    Element, HtmlToMarkdown,
    element_handler::{HandlerResult, Handlers},
    node::Node,
};
use lol_html::{RewriteStrSettings, element, errors::RewritingError, rewrite_str};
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
    #[error(transparent)]
    RewritingError(#[from] RewritingError),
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
    // Remove existing wiki dir if it exists
    let _ = fs::remove_dir_all(&wiki_dir);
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
        let md_str = wikify_html(&entry, &fs::read_to_string(&entry)?)?;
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

fn collect_text(node: &Node) -> Option<String> {
    let mut empty = true;
    let mut text = String::new();
    if node.text().is_some() {
        empty = false;
        text += &node.text().unwrap();
    }
    for node in node.children().iter() {
        if let Some(child_text) = collect_text(&node) {
            empty = false;
            text += &child_text;
        }
    }
    if empty { None } else { Some(text) }
}

fn auto_detect_lang_if_not_specified(
    handlers: &dyn Handlers,
    element: &Element,
) -> Option<htmd::element_handler::HandlerResult> {
    // If a language hint is included, prefer that.
    // for attr in element.node.attrs().iter() {
    //     log::info!("Attr: {}, {}.", attr.0, attr.1);
    //     if attr.0 == "class" && attr.1.find("language-").is_some() {
    //         return handlers.fallback(element);
    //     }
    // }
    // let text_node = element.node.find(|n| n.text().is_some())?;

    let text = collect_text(element.node).unwrap();
    // log::info!("Element text: `{}`", text);
    let mut line_num = 0;
    for _ in text.lines() {
        line_num += 1;
    }
    // Small text nodes are impossible to detect, and not super helpful. Just fallback.
    if line_num > 5 {
        let lang = betlang::detect(text.as_bytes());
        if lang.language().is_some() {
            let lang = lang.language().unwrap();
            let lang_label = lang.slug();
            // log::info!("LANG DETECT: {lang_label}");
            //  @TODO Actually return tag/info.
            let ret = format!("```{lang_label}\n{text}\n```\n");
            log::info!("Ret: {ret}");
            return Some(HandlerResult {
                content: ret,
                markdown_translated: false,
            });
        }
    }
    handlers.fallback(element)
}
fn wikify_html(entry: &Path, file_str: &str) -> Result<String, WikifyError> {
    let file_str = readable_rs::extract(
        file_str,
        entry.to_str().unwrap(),
        readable_rs::ExtractOptions {
            keep_classes: true,
            ..Default::default()
        },
    )
    .content
    .unwrap()
    .to_string();
    let new_html = rewrite_str(
        &file_str,
        RewriteStrSettings::new()
            // Rewrite .html links so they point to the markdown files instead.
            .append_element_content_handler(element!("a[href]", |el| {
                el.set_attribute(
                    "href",
                    &el.get_attribute("href")
                        .expect("Should exist")
                        .replace("html", "md"),
                )?;
                Ok(())
            }))
            // Remove verbatim language tags from code
            .append_element_content_handler(element!("code.language-verbatim", |el| {
                el.set_attribute("class", "")?;
                Ok(())
            }))
            // Remove verbatim language tags from pre
            .append_element_content_handler(element!("pre.language-verbatim", |el| {
                el.set_attribute("class", "")?;
                Ok(())
            })),
    )?;
    let converter = HtmlToMarkdown::builder()
        .add_handler(vec!["pre", "code"], auto_detect_lang_if_not_specified)
        .build();
    Ok(converter.convert(new_html)?)
}
