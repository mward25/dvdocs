use std::fs;
use std::io;
use std::path;

pub fn get_dvdoc_config_dir() -> io::Result<path::PathBuf> {
    let config_dir = dirs::config_dir();

    if config_dir.is_none() {
        log::error!("Error: config dir is none!");
        return Err(io::Error::other(
            "IDK why a config dir didn't exist... this is weird...",
        ));
    }

    Ok(config_dir.unwrap().join("dvdoc"))
}
pub fn ensure_dvdoc_config_dir() -> Result<(), io::Error> {
    fs::create_dir_all(get_dvdoc_config_dir().unwrap())?;
    Ok(())
}

pub fn get_dvdocs_cache_dir() -> io::Result<path::PathBuf> {
    let cache_dir = dirs::cache_dir();

    if cache_dir.is_none() {
        log::error!("Error: cache dir is none!");
        return Err(io::Error::other(
            "IDK why a cache dir didn't exist... this is weird...",
        ));
    }

    Ok(cache_dir.unwrap().join("dvdoc"))
}
pub fn get_dvdocs_data_dir() -> io::Result<path::PathBuf> {
    let data_dir = dirs::data_dir();

    if data_dir.is_none() {
        log::error!("Error: cache dir is none!");
        return Err(io::Error::other(
            "IDK why a cache dir didn't exist... this is weird...",
        ));
    }

    Ok(data_dir.unwrap().join("dvdoc"))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_dir_ends_with_dvdoc() {
        let path = get_dvdoc_config_dir();
        assert!(path.is_ok());
        let path = path.unwrap();
        assert!(path.iter().last().unwrap() == "dvdoc")
    }
    #[test]
    fn cache_dir_ends_with_dvdoc() {
        let path = get_dvdocs_cache_dir();
        assert!(path.is_ok());
        let path = path.unwrap();
        assert!(path.iter().last().unwrap() == "dvdoc")
    }
}
