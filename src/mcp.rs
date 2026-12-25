//! Typed access to the panel's optional stateless MCP endpoint.

use std::fmt;

use reqwest::{Method, header::ACCEPT};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Client, Error, Result, client::AuthenticationScope};

const PATH: &str = "panel/api/mcp";
const PROTOCOL_VERSION: &str = "2025-11-25";

/// Optional group of tools exposed by the panel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum McpToolset {
    /// Inbound operations.
    Inbounds,
    /// Client and group operations.
    Clients,
    /// Server, metrics, and Xray operations.
    Server,
    /// Node, host, and settings operations.
    Panel,
}

impl McpToolset {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Inbounds => "inbounds",
            Self::Clients => "clients",
            Self::Server => "server",
            Self::Panel => "panel",
        }
    }
}

/// MCP implementation metadata exchanged during initialization.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct McpImplementation {
    /// Implementation name.
    pub name: String,
    /// Implementation version.
    pub version: String,
    /// Optional human-readable name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// MCP server identification and advertised capabilities.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpInitialization {
    /// Protocol date negotiated with the panel.
    pub protocol_version: String,
    /// Panel-provided implementation metadata.
    pub server_info: McpImplementation,
    /// Supported capabilities.
    pub capabilities: McpServerCapabilities,
    /// Optional server instructions.
    pub instructions: Option<String>,
}

/// Capabilities implemented by the panel MCP service.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub struct McpServerCapabilities {
    /// Tool discovery and invocation support.
    pub tools: Option<McpToolsCapability>,
}

/// Tool capability metadata.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpToolsCapability {
    /// Whether the panel can notify clients that the tool list changed.
    pub list_changed: Option<bool>,
}

/// One page of MCP tools.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpToolPage {
    /// Tools available for this request.
    pub tools: Vec<McpTool>,
    /// Cursor for the next page, when present.
    pub next_cursor: Option<String>,
}

/// A tool and its advertised argument schema.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpTool {
    /// Tool name used to invoke it.
    pub name: String,
    /// Optional human-readable name.
    pub title: Option<String>,
    /// Description of what the tool does.
    pub description: Option<String>,
    /// Dynamic JSON Schema for tool arguments.
    pub input_schema: Value,
    /// Dynamic JSON Schema for structured results, when supplied.
    pub output_schema: Option<Value>,
    /// Optional tool behavior hints.
    pub annotations: Option<McpToolAnnotations>,
}

/// Hints attached to a tool by the panel.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpToolAnnotations {
    /// Human-readable name.
    pub title: Option<String>,
    /// Whether the tool modifies no state.
    pub read_only_hint: Option<bool>,
    /// Whether the tool may perform destructive changes.
    pub destructive_hint: Option<bool>,
    /// Whether repeated calls have the same effect as one call.
    pub idempotent_hint: Option<bool>,
    /// Whether the tool may interact with an open environment.
    pub open_world_hint: Option<bool>,
}

/// Tool output returned by the 3x-ui MCP service.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpToolResult {
    /// Whether the tool reported an application error.
    #[serde(default)]
    pub is_error: bool,
    /// Output blocks. The tagged panel emits text blocks.
    pub content: Vec<McpContent>,
}

/// An output block returned by a panel tool.
#[derive(Clone, Deserialize, Eq, PartialEq)]
#[serde(tag = "type", rename_all = "lowercase")]
#[non_exhaustive]
pub enum McpContent {
    /// Text or JSON encoded as text by the upstream tool.
    Text {
        /// Raw tool output.
        text: String,
    },
}

impl fmt::Debug for McpContent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text { text } => formatter
                .debug_struct("Text")
                .field("bytes", &text.len())
                .finish(),
        }
    }
}

/// JSON-RPC response from the stateless MCP endpoint.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum McpResponse<T> {
    /// The server processed the request successfully.
    Success {
        /// Typed method result.
        result: T,
    },
    /// The server rejected the JSON-RPC method or parameters.
    Failure {
        /// JSON-RPC error details.
        error: McpRpcError,
    },
}

/// Error returned by the server at the JSON-RPC layer.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct McpRpcError {
    /// JSON-RPC error code.
    pub code: i64,
    /// Diagnostic supplied by the server.
    pub message: String,
    /// Optional method-specific supplemental data.
    pub data: Option<Value>,
}

/// Client for 3x-ui's optional stateless JSON-RPC transport.
#[derive(Clone, Debug)]
pub struct McpApi<'client> {
    client: &'client Client,
    toolsets: String,
}

impl<'client> McpApi<'client> {
    pub(crate) const fn new(client: &'client Client) -> Self {
        Self {
            client,
            toolsets: String::new(),
        }
    }

    /// Requests the given tool groups. The default empty selection exposes all groups.
    #[must_use]
    pub fn with_toolsets(mut self, toolsets: &[McpToolset]) -> Self {
        self.toolsets = toolsets
            .iter()
            .map(|toolset| toolset.as_str())
            .collect::<Vec<_>>()
            .join(",");
        self
    }

    /// Negotiates the MCP protocol and reports the panel implementation.
    ///
    /// # Errors
    /// Returns an SDK error when the HTTP transport or response encoding fails.
    pub async fn initialize(
        &self,
        client_info: &McpImplementation,
    ) -> Result<McpResponse<McpInitialization>> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Params<'a> {
            protocol_version: &'static str,
            capabilities: Empty,
            client_info: &'a McpImplementation,
        }
        self.request(
            "initialize",
            Params {
                protocol_version: PROTOCOL_VERSION,
                capabilities: Empty {},
                client_info,
            },
        )
        .await
    }

    /// Sends the initialization notification after successful negotiation.
    ///
    /// # Errors
    /// Returns an error when the notification is rejected by the HTTP endpoint.
    pub async fn initialized(&self) -> Result<()> {
        self.send(RpcRequest::<()> {
            jsonrpc: "2.0",
            id: None,
            method: "notifications/initialized",
            params: None,
        })
        .await?;
        Ok(())
    }

    /// Confirms the stateless endpoint can process JSON-RPC requests.
    ///
    /// # Errors
    /// Returns an SDK error when the HTTP transport or response encoding fails.
    pub async fn ping(&self) -> Result<McpResponse<()>> {
        self.request::<_, McpResponse<Empty>>("ping", Empty {})
            .await
            .map(|response| match response {
                McpResponse::Success { .. } => McpResponse::Success { result: () },
                McpResponse::Failure { error } => McpResponse::Failure { error },
            })
    }

    /// Discovers available tools by optional pagination cursor.
    ///
    /// # Errors
    /// Returns an SDK error when the HTTP transport or response encoding fails.
    pub async fn list_tools(&self, cursor: Option<&str>) -> Result<McpResponse<McpToolPage>> {
        #[derive(Serialize)]
        struct Params<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            cursor: Option<&'a str>,
        }
        self.request("tools/list", Params { cursor }).await
    }

    /// Calls one named tool with arguments matching its advertised schema.
    ///
    /// # Errors
    /// Returns an SDK error when the HTTP transport or response encoding fails.
    pub async fn call_tool<A: Serialize + ?Sized>(
        &self,
        name: &str,
        arguments: &A,
    ) -> Result<McpResponse<McpToolResult>> {
        #[derive(Serialize)]
        struct Params<'a, A: ?Sized> {
            name: &'a str,
            arguments: &'a A,
        }
        self.request("tools/call", Params { name, arguments }).await
    }

    async fn request<P: Serialize, T: serde::de::DeserializeOwned>(
        &self,
        method: &'static str,
        params: P,
    ) -> Result<T> {
        #[derive(Deserialize)]
        struct Reply<T> {
            jsonrpc: String,
            id: u64,
            #[serde(flatten)]
            response: T,
        }
        let (http_method, url, bytes) = self
            .send(RpcRequest {
                jsonrpc: "2.0",
                id: Some(1),
                method,
                params: Some(params),
            })
            .await?;
        let reply: Reply<T> = serde_json::from_slice(&bytes).map_err(|source| Error::Decode {
            method: http_method.clone(),
            url: Box::new(url.clone()),
            source,
        })?;
        if reply.id != 1 || reply.jsonrpc != "2.0" {
            return Err(Error::Api {
                method: http_method,
                url: Box::new(url),
                message: "invalid MCP JSON-RPC version or response ID".into(),
            });
        }
        Ok(reply.response)
    }

    async fn send<P: Serialize>(
        &self,
        request: RpcRequest<P>,
    ) -> Result<(Method, reqwest::Url, Vec<u8>)> {
        self.client
            .execute_configured(
                Method::POST,
                PATH,
                AuthenticationScope::PanelApi,
                |builder| {
                    let builder = builder
                        .header(ACCEPT, "application/json, text/event-stream")
                        .header("MCP-Protocol-Version", PROTOCOL_VERSION)
                        .json(&request);
                    if self.toolsets.is_empty() {
                        builder
                    } else {
                        builder.query(&[("toolsets", self.toolsets.as_str())])
                    }
                },
            )
            .await
    }
}

#[derive(Deserialize, Serialize)]
struct Empty {}

#[derive(Serialize)]
struct RpcRequest<P> {
    jsonrpc: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<u64>,
    method: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<P>,
}

impl McpApi<'_> {
    /// Observe the HTTP status of a stateless MCP GET without opening a stream.
    ///
    /// HTTP 405 means GET is unsupported. HTTP 404 is ambiguous. A disabled
    /// endpoint, a wrong base path or a bare anonymous request can produce it.
    /// The SDK sends the XHR header, so a missing session normally yields 401.
    /// Verify the setting separately with an authenticated [`crate::SettingsApi::all`]
    /// call before concluding that MCP is disabled.
    ///
    /// # Errors
    /// Returns an error for any other status (including 401 and 403) or transport failure.
    pub async fn probe_get(&self) -> Result<reqwest::StatusCode> {
        match self
            .client
            .execute_configured(Method::GET, PATH, AuthenticationScope::PanelApi, |r| r)
            .await
        {
            Err(Error::HttpStatus { status, .. })
                if matches!(
                    status,
                    reqwest::StatusCode::METHOD_NOT_ALLOWED | reqwest::StatusCode::NOT_FOUND
                ) =>
            {
                Ok(status)
            }
            Err(error) => Err(error),
            Ok(_) => Err(Error::Configuration(
                "unexpected successful MCP GET response".into(),
            )),
        }
    }
}
