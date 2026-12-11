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
