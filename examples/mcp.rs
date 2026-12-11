//! Discovers the optional stateless MCP tool inventory.

use xui_rs::{Client, McpImplementation, McpResponse, McpToolset};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::builder(std::env::var("XUI_URL")?)?
        .bearer_token(std::env::var("XUI_API_TOKEN")?)
        .build()?;
    let mcp = client.mcp().with_toolsets(&[McpToolset::Server]);
    let implementation = McpImplementation {
        name: "xui-rs-example".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        title: None,
    };
    match mcp.initialize(&implementation).await? {
        McpResponse::Success { result } => {
            println!(
                "{} speaking MCP {}",
                result.server_info.name, result.protocol_version
            );
        }
        McpResponse::Failure { error } => return Err(std::io::Error::other(error.message).into()),
    }
    mcp.initialized().await?;
    let mut cursor = None;
    loop {
        match mcp.list_tools(cursor.as_deref()).await? {
            McpResponse::Success { result } => {
                for tool in result.tools {
                    println!("{}", tool.name);
                }
                cursor = result.next_cursor;
                if cursor.is_none() {
                    break;
                }
            }
            McpResponse::Failure { error } => {
                return Err(std::io::Error::other(error.message).into());
            }
        }
    }
    Ok(())
}
