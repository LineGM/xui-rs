//! Remote 3x-ui node management and monitoring.

mod api;
mod models;
pub(crate) mod wire;

#[cfg(test)]
mod contract_tests;

pub use api::NodesApi;
pub use models::{
    NodeInboundSyncMode, NodeMetric, NodeMtlsCa, NodeProbeResult, NodeRequest, NodeScheme,
    NodeStatus, NodeTlsVerifyMode, NodeUpdateChannel, NodeUpdateResult, NodeView,
    RemoteInboundOption, RemoteInboundProtocol,
};

pub use wire::{NodeCapability, NodeConfigEncoding};
