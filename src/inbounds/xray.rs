use serde::Serialize;
use serde_json::{Map, Value};

use super::InboundConfig;
use crate::{Error, Result};

/// Edits to Xray's `tcpSettings`. Omitted fields and custom headers survive.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TcpSettings {
    /// Accept the PROXY protocol from a trusted upstream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_proxy_protocol: Option<bool>,
}

/// Edits to `wsSettings`. Paths and host overrides may contain private data.
#[derive(Clone, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebSocketSettings {
    /// Accept the PROXY protocol from a trusted upstream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_proxy_protocol: Option<bool>,
    /// Request path. An empty string is distinct from omission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// HTTP Host override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// Heartbeat interval in seconds. Zero disables heartbeats.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heartbeat_period: Option<u32>,
}

/// Destination protocols supported by the panel's sniffing form.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum SniffingDestination {
    /// HTTP Host.
    Http,
    /// TLS server name.
    Tls,
    /// QUIC server name.
    Quic,
    /// Xray fake DNS mapping.
    FakeDns,
}

/// Edits to Xray sniffing. Omitted values leave the original keys untouched.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SniffingSettings {
    /// Enable or disable sniffing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Replace the destination overrides. An empty list clears them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dest_override: Option<Vec<SniffingDestination>>,
    /// Inspect metadata only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata_only: Option<bool>,
    /// Use the detected destination only for routing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_only: Option<bool>,
}

fn fields(settings: &impl Serialize) -> Result<Map<String, Value>> {
    let value = serde_json::to_value(settings).map_err(|source| Error::Encode {
        operation: "Xray settings",
        source,
    })?;
    match value {
        Value::Object(map) => Ok(map),
        _ => Err(Error::Configuration("expected Xray settings object".into())),
    }
}

fn object(value: &mut Value) -> Result<&mut Map<String, Value>> {
    value
        .as_object_mut()
        .ok_or_else(|| Error::Configuration("expected Xray object in inbound".into()))
}

impl InboundConfig {
    /// Selects TCP and merges the supplied fields into `tcpSettings`.
    ///
    /// # Errors
    /// Fails without changing the inbound if the stream or TCP settings are
    /// not objects or the supplied fields cannot be serialized.
    pub fn set_tcp(&mut self, settings: TcpSettings) -> Result<()> {
        self.set_transport("tcp", "tcpSettings", &settings)
    }

    /// Selects WebSocket and merges the supplied fields into `wsSettings`.
    /// Other transports, security settings and custom headers are preserved.
    ///
    /// # Errors
    /// Fails without changing the inbound if the stream or WebSocket settings
    /// are not objects or the supplied fields cannot be serialized.
    pub fn set_websocket(&mut self, settings: &WebSocketSettings) -> Result<()> {
        self.set_transport("ws", "wsSettings", settings)
    }

    fn set_transport(&mut self, network: &str, key: &str, settings: &impl Serialize) -> Result<()> {
        let changes = fields(settings)?;
        let stream = object(&mut self.stream_settings)?;
        let section = stream
            .entry(key)
            .or_insert_with(|| Value::Object(Map::new()));
        object(section)?.extend(changes);
        stream.insert("network".into(), network.into());
        Ok(())
    }

    /// Merges the supplied fields into `sniffing`, preserving unknown keys.
    ///
    /// # Errors
    /// Fails if the existing value is not an object or serialization fails.
    pub fn set_sniffing(&mut self, settings: &SniffingSettings) -> Result<()> {
        object(&mut self.sniffing)?.extend(fields(settings)?);
        Ok(())
    }
}
