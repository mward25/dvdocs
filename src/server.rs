use std::{process::Stdio, str::FromStr, sync::Arc, time::Duration};

use askama::Template;
use axum::{
    Router,
    http::{HeaderMap, StatusCode},
    response::Html,
    routing::{get, post},
};
use tokio::{process::Command, sync::Notify};
use tower_http::services::ServeDir;
use url::Url;

use crate::{
    cloner::{ensure_cloner_path, get_cloner_path},
    config,
};

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct Clone {
    href: String,
    name: String,
}

// impl PartialOrd for Clone {
//     fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
//         match self.href.partial_cmp(&other.href) {
//             Some(core::cmp::Ordering::Equal) => {}
//             ord => return ord,
//         }
//         self.name.partial_cmp(&other.name)
//     }
// }
#[derive(Template)]
#[template(path = "clones.jinja.html")]
struct ClonesTemplate<'a> {
    sources: &'a Vec<Clone>,
}

#[derive(Template)]
#[template(path = "homescreen.jinja.html")]
struct HomescreenTemplate {}

fn get_clone_sources() -> Vec<Clone> {
    let mut sources: Vec<Clone> = Vec::new();

    let sources_list = config::sources::read_sources().expect("Should read sources");
    for (name, source) in sources_list.sources {
        if source.is_offline() {
            sources.push(Clone {
                href: format!("/sources/display/{}/", sanitize_filename::sanitize(&name)),
                name,
            });
        }
    }
    sources.sort();
    sources
}
pub fn default_server_url() -> Url {
    Url::from_str("http://localhost:27167").expect("Should be valid")
}
pub fn default_server_address() -> String {
    let default = default_server_url();
    let default_addr = format!(
        "{}:{}",
        default.host_str().expect("Should work"),
        default.port().unwrap()
    );
    log::info!("Default addr: {default_addr}");
    default_addr
}

pub async fn start() {
    ensure_cloner_path().expect("Should return correctly");
    let clones = get_cloner_path().expect("Should return something");
    let stop = Arc::new(Notify::new());
    let trigger = stop.clone();
    let app = Router::new()
        .route(
            "/",
            get(async || {
                Html(
                    HomescreenTemplate {}
                        .render()
                        .expect("Homescreen should render"),
                )
            }),
        )
        .route(
            "/sources",
            get(async || {
                Html(
                    ClonesTemplate {
                        sources: &get_clone_sources(),
                    }
                    .render()
                    .expect("Error rendering ClonesTemplate"),
                )
            }),
        )
        .route(
            "/shutdown",
            post(async move |headers: HeaderMap| {
                if !headers.contains_key("x-dvdoc") {
                    return StatusCode::FORBIDDEN;
                }
                trigger.notify_one();
                StatusCode::OK
            }),
        )
        .route("/health", get(|| async { "dvdoc" }))
        .nest_service(
            "/sources/display",
            ServeDir::new(clones).html_as_default_extension(true),
        );

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind(default_server_address())
        .await
        .unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(async move { stop.notified().await })
        .await
        .expect("Server failed :(");
    log::info!("Server is up at '{}'", default_server_url());
}

pub fn detect_running() -> bool {
    ureq::get(default_server_url().join("health").unwrap().to_string())
        .config()
        .timeout_global(Some(Duration::from_millis(500)))
        .build()
        .call()
        .and_then(|mut res| res.body_mut().read_to_string())
        .is_ok_and(|body| body == "dvdoc")
}

pub fn stop() {
    ureq::post("http://localhost:27167/shutdown")
        .header("x-dvdoc", "True")
        .send_empty()
        .expect("Sending shouldn't fail");
}

pub fn server_up() -> Result<(), Box<dyn std::error::Error + 'static>> {
    if !detect_running() {
        let current_exe = std::env::current_exe()?;
        let mut command = Command::new(current_exe);
        command
            .args(["serve", "start"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // Only detach process on linux/unix. Cannot detach on windows :(
        #[cfg(unix)]
        {
            // Detach process
            command.process_group(0);
        }
        command.spawn()?;
    }
    Ok(())
}
pub fn server_down() -> Result<(), Box<dyn std::error::Error + 'static>> {
    if !detect_running() {
        return Err("Err: Cannot stop server that's not running".into());
    } else {
        stop();
    }
    Ok(())
}
