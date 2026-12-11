use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::{Method, header::CONTENT_TYPE};

use super::{OpenApiDocument, SponsorList, SponsorLogo};
use crate::{Client, Result, client::AuthenticationScope};

/// Panel-wide operations that do not belong to a domain controller.
#[derive(Clone, Copy, Debug)]
pub struct PanelApi<'client> {
    client: &'client Client,
}

impl<'client> PanelApi<'client> {
    pub(crate) const fn new(client: &'client Client) -> Self {
        Self { client }
    }

    /// Fetches the public sponsor directory.
    ///
    /// # Errors
    /// Returns an error when the directory is unavailable or malformed.
    pub async fn sponsors(self) -> Result<SponsorList> {
        let path = "sponsors";
        self.client
            .execute::<SponsorList, ()>(Method::GET, path, None, AuthenticationScope::Public)
            .await?
            .required(Method::GET, self.client.endpoint(path)?)
    }

    /// Downloads a sponsor logo by filename, for example `sponsor.png`.
    ///
    /// # Errors
    /// Returns an error when the logo is unavailable or exceeds the download limit.
    pub async fn sponsor_logo(self, name: &str) -> Result<SponsorLogo> {
        let name = utf8_percent_encode(name, NON_ALPHANUMERIC);
        let (headers, bytes) = self
            .client
            .execute_bytes(
                Method::GET,
                &format!("sponsors/logo/{name}"),
                AuthenticationScope::Public,
            )
            .await?;
        Ok(SponsorLogo {
            content_type: headers
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
            bytes,
        })
    }

    /// Downloads the runtime `OpenAPI` document used by the panel's API page.
    ///
    /// Unlike normal panel endpoints, this route returns the document directly
    /// rather than wrapping it in a 3x-ui response envelope. Its `servers`
    /// entry reflects the connected panel's configured base path.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or JSON decoding fails.
    pub async fn openapi(self) -> Result<OpenApiDocument> {
        self.client
            .execute_response::<OpenApiDocument, ()>(
                Method::GET,
                "panel/api/openapi.json",
                None,
                AuthenticationScope::PanelApi,
            )
            .await
    }

    /// Sends a fresh database backup to configured Telegram administrators.
    ///
    /// The v3.12.0 handler returns an empty HTTP 200 response and does not report
    /// per-recipient delivery results.
    ///
    /// # Errors
    ///
    /// Returns an error when authentication, CSRF handling, transport, or the
    /// HTTP status fails.
    pub async fn backup_to_telegram(self) -> Result<()> {
        self.client
            .execute_empty::<()>(
                Method::POST,
                "panel/api/backuptotgbot",
                None,
                AuthenticationScope::PanelApi,
            )
            .await
    }
}
