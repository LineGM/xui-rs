use std::fmt::Write;

use reqwest::{RequestBuilder, header};

use crate::{Error, Result};

pub(crate) const CAPABILITIES_HEADER: &str = "x-3x-node-caps";
pub(crate) const MASTER_PUSH_HEADER: &str = "x-3x-master-push";

const SHA256_HEADER: &str = "x-config-sha256";
const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;
#[cfg(feature = "node-zstd")]
const ZSTD_MIN_BYTES: usize = 1024;

/// Configuration envelope to use when sending requests as a managing node.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum NodeConfigEncoding {
    /// Hash the JSON body without compression.
    #[default]
    Identity,
    #[cfg(feature = "node-zstd")]
    /// Hash the JSON body and compress it with Zstandard when at least 1 KiB.
    Zstd,
}

/// A capability advertised by a node in `X-3x-Node-Caps`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum NodeCapability {
    /// Compressed node configuration envelope.
    Zstd,
    /// `AmneziaWG` kernel datapath.
    AmneziaWgKernel,
    /// Scheduled inbound resets can preserve client counters.
    PreserveClientTraffic,
    /// Multiple `WireGuard` devices per client.
    WireGuardDevices,
    /// Revisioned node traffic snapshot format v1.
    TrafficSnapshotV1,
    /// Node support for `master-routing-v1`.
    MasterRoutingV1,
    /// Node support for `scoped-inbound-remark-v1`.
    ScopedInboundRemarkV1,
    /// Node support for `conditional-replica-retire-v1`.
    ConditionalReplicaRetireV1,
    /// Node support for `bound-client-delete-v1`.
    BoundClientDeleteV1,
    /// Node support for `depletion-cutoff-v1`.
    DepletionCutoffV1,
    /// Node support for `client-delete-outcome-v1`.
    ClientDeleteOutcomeV1,
    /// Node support for `traffic-snapshot-structure-parts-v1`.
    TrafficSnapshotStructurePartsV1,
    /// Node support for `protobuf-v1`.
    ProtobufV1,
    /// An additional capability token from the node.
    Other(String),
}

impl NodeCapability {
    pub(crate) fn parse_list(value: &str) -> Vec<Self> {
        value
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| match value {
                "zstd" => Self::Zstd,
                "awg-kernel" => Self::AmneziaWgKernel,
                "preserve-client-traffic" => Self::PreserveClientTraffic,
                "wg-devices" => Self::WireGuardDevices,
                "protobuf-v1" => Self::ProtobufV1,
                "traffic-snapshot-structure-parts-v1" => Self::TrafficSnapshotStructurePartsV1,
                "client-delete-outcome-v1" => Self::ClientDeleteOutcomeV1,
                "depletion-cutoff-v1" => Self::DepletionCutoffV1,
                "bound-client-delete-v1" => Self::BoundClientDeleteV1,
                "conditional-replica-retire-v1" => Self::ConditionalReplicaRetireV1,
                "scoped-inbound-remark-v1" => Self::ScopedInboundRemarkV1,
                "master-routing-v1" => Self::MasterRoutingV1,
                "traffic-snapshot-v1" => Self::TrafficSnapshotV1,
                other => Self::Other(other.to_owned()),
            })
            .collect()
    }
}

pub(crate) struct NodeEnvelope {
    bytes: Vec<u8>,
    hash: String,
    compressed: bool,
}

impl NodeEnvelope {
    pub(crate) fn json(
        body: &(impl serde::Serialize + ?Sized),
        encoding: NodeConfigEncoding,
    ) -> Result<Self> {
        use sha2::{Digest, Sha256};

        let bytes = serde_json::to_vec(body).map_err(|source| Error::Encode {
            operation: "node configuration envelope",
            source,
        })?;
        if bytes.len() > MAX_BODY_BYTES {
            return Err(Error::Configuration(
                "3x-ui node configuration envelopes accept at most 8 MiB of JSON".into(),
            ));
        }
        let mut hash = String::with_capacity(64);
        for byte in Sha256::digest(&bytes) {
            write!(&mut hash, "{byte:02x}").expect("writing to a String is infallible");
        }
        let (bytes, compressed) = match encoding {
            NodeConfigEncoding::Identity => (bytes, false),
            #[cfg(feature = "node-zstd")]
            NodeConfigEncoding::Zstd if bytes.len() < ZSTD_MIN_BYTES => (bytes, false),
            #[cfg(feature = "node-zstd")]
            NodeConfigEncoding::Zstd => {
                let encoded = zstd::bulk::compress(&bytes, zstd::DEFAULT_COMPRESSION_LEVEL)
                    .map_err(|error| {
                        Error::Configuration(format!(
                            "could not compress the node configuration: {error}"
                        ))
                    })?;
                if encoded.len() > MAX_BODY_BYTES {
                    return Err(Error::Configuration(
                        "encoded node configuration exceeds 8 MiB".into(),
                    ));
                }
                (encoded, true)
            }
        };
        Ok(Self {
            bytes,
            hash,
            compressed,
        })
    }

    pub(crate) fn apply(&self, mut request: RequestBuilder) -> RequestBuilder {
        if self.compressed {
            request = request.header(header::CONTENT_ENCODING, "zstd");
        }
        request
            .header(header::CONTENT_TYPE, "application/json")
            .header(SHA256_HEADER, &self.hash)
            .body(self.bytes.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_json_is_rejected_before_encoding() {
        // The surrounding JSON quotes put this one byte past the wire limit.
        let body = "a".repeat(MAX_BODY_BYTES - 1);
        assert!(matches!(
            NodeEnvelope::json(&body, NodeConfigEncoding::Identity),
            Err(Error::Configuration(_))
        ));
        #[cfg(feature = "node-zstd")]
        assert!(matches!(
            NodeEnvelope::json(&body, NodeConfigEncoding::Zstd),
            Err(Error::Configuration(_))
        ));
    }

    #[cfg(feature = "node-zstd")]
    #[test]
    fn compression_threshold_counts_json_bytes_and_keeps_the_original_hash() {
        for size in [ZSTD_MIN_BYTES - 1, ZSTD_MIN_BYTES] {
            let body = "a".repeat(size - 2);
            let plain = NodeEnvelope::json(&body, NodeConfigEncoding::Identity).unwrap();
            let encoded = NodeEnvelope::json(&body, NodeConfigEncoding::Zstd).unwrap();
            assert_eq!(plain.bytes.len(), size);
            assert!(!plain.compressed);
            assert_eq!(encoded.hash, plain.hash);
            assert_eq!(encoded.compressed, size >= ZSTD_MIN_BYTES);
            if encoded.compressed {
                let restored = zstd::bulk::decompress(&encoded.bytes, size).unwrap();
                assert_eq!(restored, plain.bytes);
            } else {
                assert_eq!(encoded.bytes, plain.bytes);
            }
        }
    }
}
