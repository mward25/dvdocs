use flexi_logger::{FileSpec, Logger};
use std::fs;

/// Initialize logging for the TUI, writing to
/// `~/.local/share/dvdoc/dvdoc.log`.
pub fn init_tui() {
    let data_dir = crate::config::utils::get_dvdocs_data_dir()
        .unwrap_or_else(|_| dirs::data_dir().unwrap_or_default().join("dvdoc"));
    let _ = fs::create_dir_all(&data_dir);
    let log_path = data_dir.join("dvdoc.log");
    Logger::try_with_str("info")
        .unwrap()
        .log_to_file(FileSpec::try_from(log_path).unwrap())
        .append()
        .start()
        .unwrap();
}

/// Initialize logging for the CLI, writing to stderr.
pub fn init_cli() {
    Logger::try_with_str("info")
        .unwrap()
        .log_to_stderr()
        .start()
        .unwrap();
}
