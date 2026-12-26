use rmcp::{handler::server::wrapper::Parameters, schemars, tool, tool_router};
use serde::Deserialize;

use crate::{cli, index};

#[derive(Deserialize, schemars::JsonSchema)]
struct ListPagesParams {
    pub name: String,
}
#[derive(Deserialize, schemars::JsonSchema)]
struct SearchSourceParams {
    pub source: Option<String>,
    pub query: String,
}
#[derive(Deserialize, schemars::JsonSchema)]
struct RenderSourceParams {
    pub source: String,
    pub page: u32,
}
#[derive(Deserialize, schemars::JsonSchema)]
struct AddSourceParams {
    pub name: String,
    pub url: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct IndexSourceParams {
    pub source: String,
}

#[derive(Clone)]
pub struct DvdocMcp;

#[tool_router(server_handler)]
impl DvdocMcp {
    #[tool(description = "List all documentation sources as JSON")]
    async fn list_sources(&self) -> String {
        cli::sources_as_json().unwrap_or("".into())
    }
    #[tool(description = "List all pages of documentation in a source as JSON")]
    async fn list_pages(&self, params: Parameters<ListPagesParams>) -> String {
        serde_json::json!(cli::get_source_pages(&params.0.name).unwrap_or_default()).to_string()
    }
    #[tool(description = "Search through documentation")]
    async fn search(&self, params: Parameters<SearchSourceParams>) -> String {
        index::search_source_as_json(&params.0.source, &params.0.query, 20).unwrap_or_default()
    }
    #[tool(description = "Render a source to markdown")]
    async fn render(&self, params: Parameters<RenderSourceParams>) -> String {
        let text = cli::render_source_to_str(&params.0.source, params.0.page);
        if text.is_err() {
            format!(
                "Error: '{}' (note, a 404 means the page just doesn't exist)",
                text.err().unwrap()
            )
        } else {
            text.unwrap()
        }
    }
    #[tool(description = "Render a source to markdown")]
    async fn add(&self, params: Parameters<AddSourceParams>) -> String {
        let status = cli::add_source(&Some(params.0.url), &Some(params.0.name));
        if status.is_ok() {
            "Source added successfully".into()
        } else {
            format!("Error adding source: {}", status.err().unwrap())
        }
    }
    #[tool(description = "Render a source to markdown")]
    async fn index(&self, params: Parameters<IndexSourceParams>) -> String {
        let status = cli::index_source(&Some(params.0.source)).await;
        if status.is_ok() {
            "Source indexed successfully".into()
        } else {
            format!("Error indexing source: {}", status.err().unwrap())
        }
    }
}
