//! Discovers the optional stateless MCP tool inventory.

mod common;

use xui_rs::{McpImplementation, McpResponse, McpToolset};

#[tokio::main]
async fn main() -> common::Result<()> {
    let client = common::panel()?;
    let mcp = client.mcp().with_toolsets(&[McpToolset::Server]);
    let implementation = McpImplementation {
        name: "xui-rs-example".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        title: None,
    };
    match mcp.initialize(&implementation).await? {
        McpResponse::Success { .. } => println!("MCP initialized"),
        McpResponse::Failure { .. } => return Err("MCP initialization failed".into()),
    }
    mcp.initialized().await?;
    let mut cursor = None;
    loop {
        match mcp.list_tools(cursor.as_deref()).await? {
            McpResponse::Success { result } => {
                println!("{} tools on this page", result.tools.len());
                cursor = result.next_cursor;
                if cursor.is_none() {
                    break;
                }
            }
            McpResponse::Failure { .. } => return Err("Tool discovery failed".into()),
        }
    }
    Ok(())
}
