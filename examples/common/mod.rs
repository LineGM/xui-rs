//! Environment and privacy conventions shared by the standalone examples.

use std::{env, fmt};

use xui_rs::Client;

pub type Result<T> = std::result::Result<T, ExampleError>;

pub struct ExampleError(String);

// Returning an SDK error directly from main can print the panel path.
impl fmt::Debug for ExampleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl From<xui_rs::Error> for ExampleError {
    fn from(error: xui_rs::Error) -> Self {
        Self(format!("SDK request failed ({})", error.kind()))
    }
}

impl From<&'static str> for ExampleError {
    fn from(message: &'static str) -> Self {
        Self(message.into())
    }
}

pub fn required(name: &str) -> Result<String> {
    env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| ExampleError(format!("{name} must be set to a non-empty UTF-8 value")))
}

// Each example is a separate binary and needs only some of these helpers.
#[allow(dead_code)]
pub fn panel_url() -> Result<String> {
    resolve_url(env::var("XUI_URL"), || required("XUI_PANEL_URL"))
}

#[allow(dead_code)]
pub fn resolve_url(
    primary: std::result::Result<String, env::VarError>,
    fallback: impl FnOnce() -> Result<String>,
) -> Result<String> {
    match primary {
        Ok(url) if !url.trim().is_empty() => Ok(url),
        Err(env::VarError::NotPresent) => fallback()
            .map_err(|_| "Set XUI_URL (or the legacy XUI_PANEL_URL) to a non-empty URL".into()),
        _ => Err("XUI_URL must be a non-empty UTF-8 URL".into()),
    }
}

#[allow(dead_code)]
pub fn panel() -> Result<Client> {
    Ok(Client::builder(panel_url()?)?
        .bearer_token(required("XUI_API_TOKEN")?)
        .build()?)
}

#[allow(dead_code)]
pub fn writes_enabled() -> bool {
    env::args_os()
        .skip(1)
        .eq([std::ffi::OsString::from("--apply")])
}
