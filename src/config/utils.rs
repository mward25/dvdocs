use std::fs;
use std::io;
use std::path;

pub fn get_dvdoc_config_dir() -> io::Result<path::PathBuf> {
    let config_dir = dirs::config_dir();

    if config_dir.is_none() {
        eprintln!("Error: config dir is none!");
        return Err(io::Error::other(
            "IDK why a config dir didn't exist... this is weird...",
        ));
    }

    Ok(config_dir.unwrap().join("dvdoc"))
}
pub fn ensure_dvdoc_config_dir() -> Result<(), io::Error> {
    let _ = fs::create_dir_all(get_dvdoc_config_dir().unwrap())?;
    Ok(())
}

pub fn get_dvdocs_cache_dir() -> io::Result<path::PathBuf> {
    let cache_dir = dirs::cache_dir();

    if cache_dir.is_none() {
        eprintln!("Error: cache dir is none!");
        return Err(io::Error::other(
            "IDK why a cache dir didn't exist... this is weird...",
        ));
    }

    Ok(cache_dir.unwrap().join("dvdoc"))
}
