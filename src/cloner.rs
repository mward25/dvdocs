use std::{
    fs,
    io::{self},
    path::PathBuf,
    process::Stdio,
};

use tokio::process::Command;
use url::Url;

use crate::config::utils::get_dvdocs_data_dir;

#[derive(thiserror::Error, Debug)]
pub enum CloneError {
    #[error(transparent)]
    Io(#[from] io::Error),
}

fn _ensure_cloner_path() -> Result<(), io::Error> {
    let cloner_path = get_cloner_path()?;
    fs::create_dir_all(cloner_path)?;
    Ok(())
}
fn get_cloner_path() -> io::Result<PathBuf> {
    let data_path = get_dvdocs_data_dir()?;
    let data_path = data_path.join("clones");
    Ok(data_path)
}

fn ensure_cloner_path_for_name(name: &str) -> Result<(), io::Error> {
    let cloner_path = get_cloner_path_for_name(name)?;
    fs::create_dir_all(cloner_path)?;
    Ok(())
}
fn get_cloner_path_for_name(name: &str) -> io::Result<PathBuf> {
    Ok(get_cloner_path()?.join(sanitize_filename::sanitize(name)))
}
pub fn get_std_type(output_log: bool) -> Stdio {
    if output_log {
        Stdio::inherit()
    } else {
        Stdio::null()
    }
}

pub async fn clone_source(name: &str, url: &Url, output_log: bool) -> Result<(), CloneError> {
    ensure_cloner_path_for_name(name)?;
    let cloner_path = get_cloner_path_for_name(name)?;
    // Around 50 megabytes
    let maximum_size = 50_000_000;
    let mut args = vec![
        format!("--max-files={maximum_size}"),
        //"--single-file".to_string(),
        "-q".to_owned(),
        "-c8".to_owned(),
        "-%c5".to_owned(),
        "-%k".to_owned(),
        "--update".to_string(),
        // "--verbose".to_string(),
        url.to_string(),
        //"-n".to_owned(),
    ];
    // Make sure external resources can be gotten.
    let filters = vec![
        "+*.css", "+*.js", "+*.mjs", "+*.woff", "+*.woff2", "+*.ttf", "+*.png", "+*.jpg",
        "+*.jpeg", "+*.gif", "+*.svg", "+*.webp", "+*.ico",
    ];
    for filter in filters {
        args.push(filter.to_owned());
    }
    // Disable output for now.
    let mut httrack_process = Command::new("httrack")
        .current_dir(cloner_path)
        .args(args)
        .stdin(Stdio::null())
        .stderr(get_std_type(output_log))
        .stdout(get_std_type(output_log))
        .spawn()?;
    httrack_process
        .wait()
        .await
        .expect("Err encountered while executing httrack process");
    Ok(())
}
