use std::{
    ffi::CString,
    fs,
    io::{self},
    path::{Path, PathBuf},
    process::Stdio,
};

use rusync::{ConsoleProgressInfo, SyncOptions, Syncer};
use url::Url;

use crate::config::{self, sources::SourcesError, utils::get_dvdocs_data_dir};

#[derive(thiserror::Error, Debug)]
pub enum CloneError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    SyncError(#[from] anyhow::Error),
    #[error("Source type was not valid for cloning: {0}")]
    InvalidSource(String),
    #[error(transparent)]
    SourceError(#[from] SourcesError),
}

pub fn ensure_cloner_path() -> Result<(), io::Error> {
    let cloner_path = get_cloner_path()?;
    fs::create_dir_all(cloner_path)?;
    Ok(())
}
pub fn get_cloner_path() -> io::Result<PathBuf> {
    let data_path = get_dvdocs_data_dir()?;
    let data_path = data_path.join("clones");
    Ok(data_path)
}

pub fn ensure_cloner_path_for_name(name: &str) -> Result<(), io::Error> {
    let cloner_path = get_cloner_path_for_name(name)?;
    fs::create_dir_all(cloner_path)?;
    Ok(())
}
pub fn get_cloner_path_for_name(name: &str) -> io::Result<PathBuf> {
    Ok(get_cloner_path()?.join(sanitize_filename::sanitize(name)))
}
pub fn _get_std_type(output_log: bool) -> Stdio {
    if output_log {
        Stdio::inherit()
    } else {
        Stdio::null()
    }
}

pub async fn clone_source(name: &str, url: &Url) -> Result<(), CloneError> {
    let sources_list = config::sources::read_sources()?;
    let source = sources_list.get_source(name)?;
    match source.src_type() {
        config::sources::SourceType::Website => clone_web_source(name, url, true).await,
        config::sources::SourceType::Directory => clone_path_source(name, url).await,
        config::sources::SourceType::Undefined => Err(CloneError::InvalidSource(format!(
            "name: '{}', type: '{}'",
            name,
            source.src_type()
        ))),
    }
}

pub fn unclone_source(name: &str) -> Result<(), CloneError> {
    let path = get_cloner_path_for_name(name)?;
    // Ignore error
    let _ = fs::remove_dir_all(path);
    Ok(())
}

pub async fn clone_path_source(name: &str, url: &Url) -> Result<(), CloneError> {
    ensure_cloner_path_for_name(name)?;
    let cloner_path = get_cloner_path_for_name(name)?;
    let url_str = &url.path().to_string();
    let source = Path::new(url_str);
    let syncer = Syncer::new(
        source,
        &cloner_path,
        SyncOptions::default(),
        Box::new(ConsoleProgressInfo::new()),
    );

    let files = syncer.sync()?;
    log::info!("Synced {} files.", files.num_files);

    Ok(())
}

pub async fn clone_web_source(name: &str, url: &Url, _output_log: bool) -> Result<(), CloneError> {
    ensure_cloner_path_for_name(name)?;
    let cloner_path = get_cloner_path_for_name(name)?;
    // Around 50 megabytes
    let maximum_size = 50_000_000;
    let mut args = vec![
        CString::new(format!("--max-files={maximum_size}")).unwrap(),
        //"--single-file".to_string(),
        CString::new("-q").unwrap(),
        CString::new("-c8").unwrap(),
        CString::new("-%c5").unwrap(),
        CString::new("-%k").unwrap(),
        CString::new("--update").unwrap(),
        // "--verbose".to_string(),
        CString::new(url.to_string()).unwrap(),
        CString::new("--path").unwrap(),
        CString::new(
            cloner_path
                .to_str()
                .expect("Path should be able to be str :("),
        )
        .unwrap(),
        //"-n".to_owned(),
    ];
    // Make sure external resources can be gotten.
    let filters = vec![
        "+*.css", "+*.js", "+*.mjs", "+*.woff", "+*.woff2", "+*.ttf", "+*.png", "+*.jpg",
        "+*.jpeg", "+*.gif", "+*.svg", "+*.webp", "+*.ico",
    ];
    for filter in filters {
        args.push(CString::new(filter).unwrap());
    }
    httrack_sys::run_hts_cli(&args);
    // // Disable output for now.
    // let mut httrack_process = Command::new("httrack")
    //     .current_dir(cloner_path)
    //     .args(args)
    //     .stdin(Stdio::null())
    //     .stderr(get_std_type(output_log))
    //     .stdout(get_std_type(output_log))
    //     .spawn()?;
    // httrack_process
    //     .wait()
    //     .await
    //     .expect("Err encountered while executing httrack process");
    Ok(())
}
