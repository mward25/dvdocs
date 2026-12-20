use rmcp::{handler::server::wrapper::Parameters, schemars, tool, tool_router};
use serde::Deserialize;

use crate::cli;

#[derive(Deserialize, schemars::JsonSchema)]
struct ListPagesParams {
    pub name: String,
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
}
