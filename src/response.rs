use reqwest::{Method, Url};
use serde::{Deserialize, Deserializer};

use crate::{Error, Result};

#[derive(Debug, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub(crate) struct ApiResponse<T> {
    pub(crate) success: bool,
    #[serde(default)]
    pub(crate) msg: String,
    #[serde(default)]
    pub(crate) obj: Option<T>,
}

impl<T> ApiResponse<T> {
    pub(crate) fn required(self, method: Method, url: Url) -> Result<T> {
        self.obj.ok_or_else(|| Error::MissingObject {
            method,
            url: Box::new(url),
        })
    }
}

pub(crate) fn null_default<'de, D, T>(deserializer: D) -> std::result::Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}

// The public compatibility maps cannot express null values. Only report GUIDs
// with observations, keeping an explicit empty slice for measured inactivity.
#[derive(Deserialize)]
#[serde(transparent)]
pub(crate) struct ActivityReports(
    #[serde(deserialize_with = "null_default")]
    std::collections::HashMap<String, Option<Vec<String>>>,
);

impl ActivityReports {
    pub(crate) fn observed(self) -> crate::ActiveInboundsByGuid {
        self.0
            .into_iter()
            .filter_map(|(guid, tags)| tags.map(|tags| (guid, tags)))
            .collect()
    }
}

pub(crate) fn observed_activity<'de, D>(
    deserializer: D,
) -> std::result::Result<crate::ActiveInboundsByGuid, D::Error>
where
    D: Deserializer<'de>,
{
    ActivityReports::deserialize(deserializer).map(ActivityReports::observed)
}
