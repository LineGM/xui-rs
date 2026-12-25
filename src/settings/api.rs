#![allow(clippy::missing_errors_doc)]

use std::collections::BTreeMap;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::Method;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::models::{
    ApiTokenCreateRequest, ApiTokenMetadata, ApiTokenScope, BalancerStatus, CreatedApiToken,
    EffectiveDefaults, FactoryDefaults, GeoCategoryPage, GeoEntryPage, GeoFile, GeodataTokenIssue,
    MoveDirection, OutboundDocuments, OutboundSubscription, OutboundSubscriptionInput,
    OutboundTestMode, OutboundTestResult, OutboundTraffic, PanelRestart, PanelSettingsUpdate,
    PanelSettingsView, PiaAccount, PiaCountry, PiaKey, PiaServers, RouteTestRequest,
    RouteTestResult, SensitivePayload, SmtpTestResult, TgBotCapabilities, UserCredentialsUpdate,
    WarpRegistration, XraySettingsSnapshot,
};
use crate::{
    Client, Error, Result, XrayConfig, client::AuthenticationScope, response::ApiResponse,
};

const SETTINGS_ROOT: &str = "panel/api/setting";
const XRAY_ROOT: &str = "panel/api/xray";

/// Panel settings, credentials, notification tests, and API-token operations.
#[derive(Clone, Copy, Debug)]
pub struct SettingsApi<'client> {
    client: &'client Client,
}

impl<'client> SettingsApi<'client> {
    pub(crate) const fn new(client: &'client Client) -> Self {
        Self { client }
    }

    /// Returns the browser-safe base settings and secret-presence flags.
    /// Use [`Self::all_detailed`] for traffic alerts, inbound ordering and manual HWID import.
    pub async fn all(self) -> Result<PanelSettingsView> {
        self.post_object("all", None::<&()>).await
    }

    /// Sends a test notification through the configured Discord bot.
    pub async fn test_discord(self) -> Result<()> {
        self.post_empty("testDiscord", None::<&()>).await
    }

    /// Sends a test notification through the configured `WeChat` integration.
    pub async fn test_wechat(self) -> Result<()> {
        self.post_empty("testWechat", None::<&()>).await
    }

    /// Reads the running Telegram bot's inline-mode and group-privacy capabilities.
    pub async fn telegram_bot_capabilities(self) -> Result<TgBotCapabilities> {
        self.post_object("tgBotCapabilities", None::<&()>).await
    }

    /// Returns host-derived effective defaults.
    pub async fn defaults(self) -> Result<EffectiveDefaults> {
        self.post_object("defaultSettings", None::<&()>).await
    }

    /// Returns the source defaults as setting-name/value pairs.
    ///
    pub async fn factory_defaults(self) -> Result<FactoryDefaults> {
        self.post_object("factoryDefaults", None::<&()>).await
    }

    /// Replaces the base settings while preserving the four extended preferences.
    ///
    /// Reads the current options from `setting/all` before sending `setting/update`.
    /// An unsuccessful or incomplete read prevents the write. Other writers can
    /// change the panel between these requests. For an explicit replacement in
    /// one call, supply all four options to [`Self::update_detailed`].
    pub async fn update(self, update: &PanelSettingsUpdate) -> Result<()> {
        self.update_detailed(update, &crate::PanelOptions::default())
            .await
    }

    /// Validates a Go regular expression with the panel runtime.
    ///
    pub async fn validate_regex(self, regex: &str) -> Result<()> {
        #[derive(Serialize)]
        struct Body<'a> {
            regex: &'a str,
        }
        self.post_empty("validateRegex", Some(&Body { regex }))
            .await
    }

    /// Replaces the currently authenticated panel user's credentials.
    pub async fn update_user(self, update: &UserCredentialsUpdate) -> Result<()> {
        self.post_empty("updateUser", Some(update)).await
    }

    /// Schedules a panel process restart after the upstream three-second delay.
    pub async fn restart_panel(self) -> Result<PanelRestart> {
        self.post_object("restartPanel", None::<&()>).await
    }

    /// Returns the panel's default Xray template.
    pub async fn default_xray_config(self) -> Result<XrayConfig> {
        self.get_object("getDefaultJsonConfig").await
    }

    /// Lists API-token metadata. Plaintext tokens are never included.
    pub async fn api_tokens(self) -> Result<Vec<ApiTokenMetadata>> {
        self.get_object("apiTokens").await
    }

    /// Creates an API token and returns its plaintext exactly once.
    pub async fn create_api_token(
        self,
        request: &ApiTokenCreateRequest,
    ) -> Result<CreatedApiToken> {
        self.post_form_object("apiTokens/create", request).await
    }

    /// Permanently deletes an API token after verifying its expected scope.
    pub async fn delete_api_token(self, id: i64, expected_scope: ApiTokenScope) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            expected_scope: &'a str,
        }
        self.post_empty(
            &format!("apiTokens/delete/{id}"),
            Some(&Body {
                expected_scope: expected_scope.as_str(),
            }),
        )
        .await
    }

    /// Enables or disables an API token after verifying its expected scope.
    pub async fn set_api_token_enabled(
        self,
        id: i64,
        expected_scope: ApiTokenScope,
        enabled: bool,
    ) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body {
            enabled: bool,
            expected_scope: &'static str,
        }
        self.post_empty(
            &format!("apiTokens/setEnabled/{id}"),
            Some(&Body {
                enabled,
                expected_scope: expected_scope.as_str(),
            }),
        )
        .await
    }

    /// Tests the currently saved SMTP configuration.
    ///
    /// Unlike normal panel envelopes, an SMTP connectivity failure is a typed
    /// successful HTTP response with `success: false` and a diagnostic stage.
    pub async fn test_smtp(self) -> Result<SmtpTestResult> {
        let path = format!("{SETTINGS_ROOT}/testSmtp");
        let result = self
            .client
            .execute_response::<SmtpTestResult, ()>(
                Method::POST,
                &path,
                None,
                AuthenticationScope::PanelApi,
            )
            .await?;
        if !result.success && result.stage.is_empty() {
            return Err(Error::Api {
                method: Method::POST,
                url: Box::new(self.client.endpoint(&path)?),
                message: if result.message.is_empty() {
                    "SMTP test is unavailable".to_owned()
                } else {
                    result.message
                },
            });
        }
        Ok(result)
    }

    /// Sends a Telegram test notification using the saved bot configuration.
    pub async fn test_telegram(self) -> Result<()> {
        self.post_empty("testTgBot", None::<&()>).await
    }

    async fn get_object<T>(self, suffix: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("{SETTINGS_ROOT}/{suffix}");
        let envelope = self
            .client
            .execute::<T, ()>(Method::GET, &path, None, AuthenticationScope::PanelApi)
            .await?;
        required_object(self.client, Method::GET, &path, envelope)
    }

    async fn post_object<T, B>(self, suffix: &str, body: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let path = format!("{SETTINGS_ROOT}/{suffix}");
        let envelope = self
            .client
            .execute(Method::POST, &path, body, AuthenticationScope::PanelApi)
            .await?;
        required_object(self.client, Method::POST, &path, envelope)
    }

    async fn post_form_object<T, B>(self, suffix: &str, form: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let path = format!("{SETTINGS_ROOT}/{suffix}");
        let envelope = self
            .client
            .execute_form(Method::POST, &path, form, AuthenticationScope::PanelApi)
            .await?;
        required_object(self.client, Method::POST, &path, envelope)
    }

    async fn post_empty<B>(self, suffix: &str, body: Option<&B>) -> Result<()>
    where
        B: Serialize + ?Sized,
    {
        let path = format!("{SETTINGS_ROOT}/{suffix}");
        self.client
            .execute::<Value, B>(Method::POST, &path, body, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }
}

/// Xray template, integration, routing-test, and outbound-subscription operations.
#[derive(Clone, Copy, Debug)]
pub struct XraySettingsApi<'client> {
    client: &'client Client,
}

impl<'client> XraySettingsApi<'client> {
    pub(crate) const fn new(client: &'client Client) -> Self {
        Self { client }
    }

    /// Returns the default Xray template.
    pub async fn default_config(self) -> Result<XrayConfig> {
        self.get_object("getDefaultJsonConfig").await
    }

    /// Returns cumulative traffic for every outbound.
    pub async fn outbounds_traffic(self) -> Result<Vec<OutboundTraffic>> {
        self.get_object("getOutboundsTraffic").await
    }

    /// Returns the most recent Xray startup or reload result.
    pub async fn xray_result(self) -> Result<String> {
        self.get_object("getXrayResult").await
    }

    /// Returns and decodes the panel's nested-string Xray settings response.
    pub async fn settings(self) -> Result<XraySettingsSnapshot> {
        let path = format!("{XRAY_ROOT}/");
        let envelope = self
            .client
            .execute::<String, ()>(Method::POST, &path, None, AuthenticationScope::PanelApi)
            .await?;
        let raw = required_object(self.client, Method::POST, &path, envelope)?;
        let url = self.client.endpoint(&path)?;
        serde_json::from_str(&raw).map_err(|source| Error::Decode {
            method: Method::POST,
            url: Box::new(url),
            source,
        })
    }

    /// Replaces the Xray template and outbound-test URL, serializing JSON automatically.
    pub async fn update(self, config: &XrayConfig, outbound_test_url: &str) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Form<'a> {
            xray_setting: String,
            outbound_test_url: &'a str,
        }
        let xray_setting = serde_json::to_string(config).map_err(|source| Error::Encode {
            operation: "update Xray settings",
            source,
        })?;
        self.post_form_empty(
            "update",
            &Form {
                xray_setting,
                outbound_test_url,
            },
        )
        .await
    }

    /// Returns stored WARP account data.
    pub async fn warp_data(self) -> Result<SensitivePayload> {
        self.integration("warp", "data", None::<&()>).await
    }
    /// Deletes stored WARP account data.
    pub async fn delete_warp(self) -> Result<()> {
        self.integration_empty("warp", "del", None::<&()>).await
    }
    /// Returns generated WARP Xray configuration.
    pub async fn warp_config(self) -> Result<SensitivePayload> {
        self.integration("warp", "config", None::<&()>).await
    }
    /// Registers WARP using optional existing key material.
    pub async fn register_warp(self, registration: &WarpRegistration) -> Result<SensitivePayload> {
        self.integration("warp", "reg", Some(registration)).await
    }
    /// Enrolls a separate WARP MASQUE device and returns the generated credentials.
    pub async fn register_warp_masque(self) -> Result<super::WarpMasqueRegistration> {
        let payload: SensitivePayload = self.integration("warp", "regMasque", None::<&()>).await?;
        let url = self
            .client
            .endpoint(&format!("{XRAY_ROOT}/warp/regMasque"))?;
        serde_json::from_str(payload.as_str()).map_err(|source| Error::Decode {
            method: Method::POST,
            url: Box::new(url),
            source,
        })
    }

    /// Rotates the WARP address immediately.
    pub async fn change_warp_ip(self) -> Result<SensitivePayload> {
        self.integration("warp", "changeIp", None::<&()>).await
    }
    /// Applies a WARP license string.
    pub async fn set_warp_license(self, license: &str) -> Result<SensitivePayload> {
        #[derive(Serialize)]
        struct Form<'a> {
            license: &'a str,
        }
        self.integration("warp", "license", Some(&Form { license }))
            .await
    }
    /// Sets the automatic WARP rotation interval.
    pub async fn set_warp_update_interval(self, interval: u32) -> Result<()> {
        #[derive(Serialize)]
        struct Form {
            interval: u32,
        }
        self.integration_empty("warp", "interval", Some(&Form { interval }))
            .await
    }

    /// Returns `NordVPN` countries.
    pub async fn nord_countries(self) -> Result<SensitivePayload> {
        self.integration("nord", "countries", None::<&()>).await
    }
    /// Returns `NordVPN` servers for a country identifier.
    pub async fn nord_servers(self, country_id: &str) -> Result<SensitivePayload> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Form<'a> {
            country_id: &'a str,
        }
        self.integration("nord", "servers", Some(&Form { country_id }))
            .await
    }
    /// Exchanges a `NordVPN` access token for credentials.
    pub async fn register_nord(self, token: &str) -> Result<SensitivePayload> {
        #[derive(Serialize)]
        struct Form<'a> {
            token: &'a str,
        }
        self.integration("nord", "reg", Some(&Form { token })).await
    }
    /// Stores a `NordVPN` private key.
    pub async fn set_nord_key(self, key: &str) -> Result<SensitivePayload> {
        #[derive(Serialize)]
        struct Form<'a> {
            key: &'a str,
        }
        self.integration("nord", "setKey", Some(&Form { key }))
            .await
    }
    /// Returns stored `NordVPN` data.
    pub async fn nord_data(self) -> Result<SensitivePayload> {
        self.integration("nord", "data", None::<&()>).await
    }
    /// Deletes stored `NordVPN` data.
    pub async fn delete_nord(self) -> Result<()> {
        self.integration_empty("nord", "del", None::<&()>).await
    }

    /// Returns PIA countries from the provider's signed server list.
    pub async fn pia_countries(self) -> Result<Vec<PiaCountry>> {
        self.integration("pia", "countries", None::<&()>).await
    }

    /// Returns PIA `WireGuard` servers for a country code.
    pub async fn pia_servers(self, country_code: &str) -> Result<PiaServers> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Form<'a> {
            country_code: &'a str,
        }
        self.integration("pia", "servers", Some(&Form { country_code }))
            .await
    }

    /// Signs in to PIA and stores the resulting account data.
    pub async fn register_pia(self, username: &str, password: &str) -> Result<PiaAccount> {
        #[derive(Serialize)]
        struct Form<'a> {
            username: &'a str,
            password: &'a str,
        }
        self.integration("pia", "reg", Some(&Form { username, password }))
            .await
    }

    /// Returns the stored PIA account hint.
    pub async fn pia_data(self) -> Result<PiaAccount> {
        self.integration("pia", "data", None::<&()>).await
    }

    /// Deletes stored PIA credentials.
    pub async fn delete_pia(self) -> Result<()> {
        self.integration_empty("pia", "del", None::<&()>).await
    }

    /// Registers a PIA `WireGuard` key against the selected server.
    pub async fn add_pia_key(self, hostname: &str) -> Result<PiaKey> {
        #[derive(Serialize)]
        struct Form<'a> {
            hostname: &'a str,
        }
        self.integration("pia", "addKey", Some(&Form { hostname }))
            .await
    }

    /// Lists geosite and geoip databases from Xray's active asset directory.
    pub async fn geodata_files(self) -> Result<Vec<GeoFile>> {
        self.get_object("geodata/files").await
    }

    /// Returns one filtered page of categories from a geodata database.
    pub async fn geodata_categories(
        self,
        file: &str,
        query: &str,
        offset: u32,
        limit: u16,
    ) -> Result<GeoCategoryPage> {
        #[derive(Serialize)]
        struct Query<'a> {
            file: &'a str,
            q: &'a str,
            offset: u32,
            limit: u16,
        }
        let path = format!("{XRAY_ROOT}/geodata/categories");
        let envelope = self
            .client
            .execute_query::<GeoCategoryPage, _>(
                Method::GET,
                &path,
                &Query {
                    file,
                    q: query,
                    offset,
                    limit,
                },
                AuthenticationScope::PanelApi,
            )
            .await?;
        required_object(self.client, Method::GET, &path, envelope)
    }

    /// Returns one filtered page of rules inside a geodata category.
    pub async fn geodata_entries(
        self,
        file: &str,
        code: &str,
        query: &str,
        offset: u32,
        limit: u16,
    ) -> Result<GeoEntryPage> {
        #[derive(Serialize)]
        struct Query<'a> {
            file: &'a str,
            code: &'a str,
            q: &'a str,
            offset: u32,
            limit: u16,
        }
        let path = format!("{XRAY_ROOT}/geodata/entries");
        let envelope = self
            .client
            .execute_query::<GeoEntryPage, _>(
                Method::GET,
                &path,
                &Query {
                    file,
                    code,
                    q: query,
                    offset,
                    limit,
                },
                AuthenticationScope::PanelApi,
            )
            .await?;
        required_object(self.client, Method::GET, &path, envelope)
    }

    /// Validates up to 500 geosite or geoip routing tokens.
    pub async fn validate_geodata_tokens(
        self,
        ip: bool,
        tokens: &[impl AsRef<str>],
    ) -> Result<Vec<GeodataTokenIssue>> {
        #[derive(Serialize)]
        struct Form<'a> {
            kind: &'a str,
            tokens: String,
        }
        let tokens = tokens
            .iter()
            .map(AsRef::as_ref)
            .collect::<Vec<_>>()
            .join(",");
        self.post_form_object(
            "geodata/validate",
            &Form {
                kind: if ip { "ip" } else { "site" },
                tokens,
            },
        )
        .await
    }

    /// Resets traffic counters for one outbound tag.
    pub async fn reset_outbound_traffic(self, tag: &str) -> Result<()> {
        #[derive(Serialize)]
        struct Form<'a> {
            tag: &'a str,
        }
        self.post_form_empty("resetOutboundsTraffic", &Form { tag })
            .await
    }

    /// Tests one outbound, automatically encoding nested Xray JSON.
    pub async fn test_outbound(
        self,
        outbound: &Value,
        all_outbounds: Option<&[Value]>,
        mode: OutboundTestMode,
    ) -> Result<OutboundTestResult> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Form<'a> {
            outbound: &'a str,
            all_outbounds: &'a str,
            mode: &'a str,
        }

        let outbound = encode_json("test outbound", outbound)?;
        let all_outbounds = encode_optional_json("test outbound dependencies", all_outbounds)?;
        self.post_form_object(
            "testOutbound",
            &Form {
                outbound: &outbound,
                all_outbounds: &all_outbounds,
                mode: mode.as_str(),
            },
        )
        .await
    }

    /// Tests up to 50 outbounds in one shared Xray instance.
    pub async fn test_outbounds(
        self,
        outbounds: &[Value],
        all_outbounds: Option<&[Value]>,
        mode: OutboundTestMode,
    ) -> Result<Vec<OutboundTestResult>> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Form<'a> {
            outbounds: &'a str,
            all_outbounds: &'a str,
            mode: &'a str,
        }

        let outbounds = encode_json("test outbounds", outbounds)?;
        let all_outbounds = encode_optional_json("test outbound dependencies", all_outbounds)?;
        self.post_form_object(
            "testOutbounds",
            &Form {
                outbounds: &outbounds,
                all_outbounds: &all_outbounds,
                mode: mode.as_str(),
            },
        )
        .await
    }

    /// Returns live status for comma-separated balancer tags.
    pub async fn balancer_status(
        self,
        tags: &[impl AsRef<str>],
    ) -> Result<BTreeMap<String, BalancerStatus>> {
        #[derive(Serialize)]
        struct Form {
            tags: String,
        }
        let tags = tags.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(",");
        self.post_form_object("balancerStatus", &Form { tags })
            .await
    }

    /// Forces a balancer target, or clears the override when `target` is empty.
    pub async fn set_balancer_override(self, tag: &str, target: &str) -> Result<()> {
        #[derive(Serialize)]
        struct Form<'a> {
            tag: &'a str,
            target: &'a str,
        }
        self.post_form_empty("balancerOverride", &Form { tag, target })
            .await
    }

    /// Asks the running Xray router how it would route a synthetic connection.
    pub async fn test_route(self, request: &RouteTestRequest) -> Result<RouteTestResult> {
        self.post_form_object("routeTest", request).await
    }

    /// Lists stored remote outbound subscriptions.
    pub async fn outbound_subscriptions(self) -> Result<Vec<OutboundSubscription>> {
        self.get_object("outbound-subs").await
    }
    /// Creates a remote outbound subscription.
    pub async fn create_outbound_subscription(
        self,
        input: &OutboundSubscriptionInput,
    ) -> Result<OutboundSubscription> {
        self.post_form_object("outbound-subs", input).await
    }
    /// Refreshes and returns parsed outbounds for a subscription.
    pub async fn refresh_outbound_subscription(self, id: i64) -> Result<OutboundDocuments> {
        self.post_form_object(&format!("outbound-subs/{id}/refresh"), &())
            .await
    }
    /// Moves a subscription up or down in merge order.
    pub async fn move_outbound_subscription(self, id: i64, direction: MoveDirection) -> Result<()> {
        #[derive(Serialize)]
        struct Form<'a> {
            dir: &'a str,
        }
        self.post_form_empty(
            &format!("outbound-subs/{id}/move"),
            &Form {
                dir: direction.as_str(),
            },
        )
        .await
    }
    /// Replaces a stored outbound subscription.
    pub async fn update_outbound_subscription(
        self,
        id: i64,
        input: &OutboundSubscriptionInput,
    ) -> Result<()> {
        self.post_form_empty(&format!("outbound-subs/{id}"), input)
            .await
    }
    /// Deletes a subscription with HTTP DELETE.
    pub async fn delete_outbound_subscription(self, id: i64) -> Result<()> {
        let path = format!("{XRAY_ROOT}/outbound-subs/{id}");
        self.client
            .execute::<Value, ()>(Method::DELETE, &path, None, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }
    /// Deletes a subscription through the POST compatibility alias.
    pub async fn delete_outbound_subscription_via_post(self, id: i64) -> Result<()> {
        self.post_form_empty(&format!("outbound-subs/{id}/del"), &())
            .await
    }
    /// Fetches and parses a remote subscription without retaining it.
    pub async fn parse_outbound_subscription(
        self,
        url: &str,
        allow_private: bool,
        allow_insecure: bool,
    ) -> Result<OutboundDocuments> {
        self.parse_outbound_subscription_with_user_agent(url, allow_private, allow_insecure, "")
            .await
    }

    /// Fetches a remote subscription with a custom user agent without retaining it.
    pub async fn parse_outbound_subscription_with_user_agent(
        self,
        url: &str,
        allow_private: bool,
        allow_insecure: bool,
        user_agent: &str,
    ) -> Result<OutboundDocuments> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Form<'a> {
            url: &'a str,
            allow_private: bool,
            allow_insecure: bool,
            user_agent: &'a str,
        }
        self.post_form_object(
            "outbound-subs/parse",
            &Form {
                url,
                allow_private,
                allow_insecure,
                user_agent,
            },
        )
        .await
    }

    async fn integration<T, B>(self, family: &str, action: &str, form: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let path = format!("{XRAY_ROOT}/{family}/{}", segment(action));
        let envelope = match form {
            Some(form) => {
                self.client
                    .execute_form(Method::POST, &path, form, AuthenticationScope::PanelApi)
                    .await?
            }
            None => {
                self.client
                    .execute::<T, ()>(Method::POST, &path, None, AuthenticationScope::PanelApi)
                    .await?
            }
        };
        required_object(self.client, Method::POST, &path, envelope)
    }

    async fn integration_empty<B>(self, family: &str, action: &str, form: Option<&B>) -> Result<()>
    where
        B: Serialize + ?Sized,
    {
        let path = format!("{XRAY_ROOT}/{family}/{}", segment(action));
        match form {
            Some(form) => {
                self.client
                    .execute_form::<Value, _>(
                        Method::POST,
                        &path,
                        form,
                        AuthenticationScope::PanelApi,
                    )
                    .await?;
            }
            None => {
                self.client
                    .execute::<Value, ()>(Method::POST, &path, None, AuthenticationScope::PanelApi)
                    .await?;
            }
        }
        Ok(())
    }

    async fn get_object<T>(self, suffix: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("{XRAY_ROOT}/{suffix}");
        let envelope = self
            .client
            .execute::<T, ()>(Method::GET, &path, None, AuthenticationScope::PanelApi)
            .await?;
        required_object(self.client, Method::GET, &path, envelope)
    }

    async fn post_form_object<T, B>(self, suffix: &str, form: &B) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let path = format!("{XRAY_ROOT}/{suffix}");
        let envelope = self
            .client
            .execute_form(Method::POST, &path, form, AuthenticationScope::PanelApi)
            .await?;
        required_object(self.client, Method::POST, &path, envelope)
    }

    async fn post_form_empty<B>(self, suffix: &str, form: &B) -> Result<()>
    where
        B: Serialize + ?Sized,
    {
        let path = format!("{XRAY_ROOT}/{suffix}");
        self.client
            .execute_form::<Value, _>(Method::POST, &path, form, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }
}

fn required_object<T>(
    client: &Client,
    method: Method,
    path: &str,
    envelope: ApiResponse<T>,
) -> Result<T> {
    let url = client.endpoint(path)?;
    envelope.obj.ok_or_else(|| Error::MissingObject {
        method,
        url: Box::new(url),
    })
}

fn encode_json<T: Serialize + ?Sized>(operation: &'static str, value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|source| Error::Encode { operation, source })
}

fn encode_optional_json<T: Serialize + ?Sized>(
    operation: &'static str,
    value: Option<&T>,
) -> Result<String> {
    value.map_or_else(|| Ok(String::new()), |value| encode_json(operation, value))
}

fn segment(value: &str) -> String {
    utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
}

impl XraySettingsApi<'_> {
    /// Read routing layers applied by managing panels.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn master_routing(self) -> Result<Vec<crate::MasterRouting>> {
        self.get_object("masterRouting").await
    }

    /// Apply the routing layer for one master on a managed node.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn apply_master_routing(
        self,
        master_guid: &str,
        rules: &[Value],
    ) -> Result<crate::MasterRoutingAck> {
        let path = "panel/api/xray/masterRouting";
        let response = self
            .client
            .execute_master(
                path,
                master_guid,
                &serde_json::json!({"masterGuid":master_guid,"rules":rules}),
                crate::client::Rejection::Standard,
            )
            .await?;
        required_object(self.client, Method::POST, path, response)
    }

    /// Remove one stored master routing layer.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn remove_master_routing(self, master_guid: &str) -> Result<()> {
        self.client
            .execute_form::<Value, _>(
                Method::POST,
                "panel/api/xray/masterRouting/remove",
                &[("masterGuid", master_guid)],
                AuthenticationScope::PanelApi,
            )
            .await?;
        Ok(())
    }

    /// Inspect the profile on a panel with experimental `OpenVPN` support enabled.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn openvpn_preflight(
        self,
        profile: &crate::OpenVpnProfile,
    ) -> Result<crate::OpenVpnPreflightReport> {
        let path = "panel/api/xray/openvpnPreflight";
        let response = self
            .client
            .execute(
                Method::POST,
                path,
                Some(profile),
                AuthenticationScope::PanelApi,
            )
            .await?;
        required_object(self.client, Method::POST, path, response)
    }

    /// Read `OpenVPN` states by outbound tag.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn openvpn_status(self) -> Result<BTreeMap<String, crate::OpenVpnStatus>> {
        self.get_object("openvpnStatus").await
    }

    /// Explicitly reconnect the selected `OpenVPN` outbound.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn reconnect_openvpn(self, tag: &str) -> Result<()> {
        self.client
            .execute_form::<Value, _>(
                Method::POST,
                "panel/api/xray/reconnectOpenVPN",
                &[("tag", tag)],
                AuthenticationScope::PanelApi,
            )
            .await?;
        Ok(())
    }

    /// Parse a sensitive outbound link, optionally accepting proxy imports.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn parse_outbound_link(self, link: &str, include_proxy: bool) -> Result<XrayConfig> {
        self.post_form_object(
            "parseOutboundLink",
            &[
                ("link", link),
                ("includeProxy", if include_proxy { "true" } else { "false" }),
            ],
        )
        .await
    }

    /// Register PIA credentials and explicitly choose automatic renewal.
    ///
    /// The panel requires `NODE_TOKEN_ENCRYPTION` when `auto_renew` is true
    /// so it can store the password encrypted and renew the 24-hour token.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn register_pia_with_renewal(
        self,
        username: &str,
        password: &str,
        auto_renew: bool,
    ) -> Result<PiaAccount> {
        self.integration(
            "pia",
            "reg",
            Some(&[
                ("username", username),
                ("password", password),
                ("autoRenew", if auto_renew { "true" } else { "false" }),
            ]),
        )
        .await
    }
}

impl SettingsApi<'_> {
    /// Read the panel settings and the additional alert, ordering and HWID options.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn all_detailed(self) -> Result<crate::PanelSettingsDetails> {
        self.post_object("all", None::<&()>).await
    }

    /// Replace the base settings and apply explicit extended preferences.
    ///
    /// A complete set of options requires only the update request. If any field
    /// is absent, read current preferences once and fill only the missing fields.
    /// Explicit zero, false and empty strings are sent unchanged.
    ///
    /// # Errors
    /// Returns an error if the panel rejects a request, a response is invalid,
    /// transport fails or a required preference cannot be read. An unsuccessful
    /// preliminary read prevents the update.
    pub async fn update_detailed(
        self,
        update: &PanelSettingsUpdate,
        extra: &crate::PanelOptions,
    ) -> Result<()> {
        #[derive(Serialize)]
        struct Body<'a> {
            #[serde(flatten)]
            base: &'a PanelSettingsUpdate,
            #[serde(flatten)]
            extra: &'a crate::PanelOptions,
        }
        // Keep the read and replacement together across clones of this client.
        let _guard = self.client.lock_settings_update().await;
        let mut options = extra.clone();
        if !complete_options(&options) {
            let current: crate::PanelOptions = self.post_object("all", None::<&()>).await?;
            options.client_traffic_alert_mb = options
                .client_traffic_alert_mb
                .or(current.client_traffic_alert_mb);
            options.client_traffic_alert_minutes = options
                .client_traffic_alert_minutes
                .or(current.client_traffic_alert_minutes);
            options.inbound_list_order = options.inbound_list_order.or(current.inbound_list_order);
            options.sub_hwid_manual_import_on_page = options
                .sub_hwid_manual_import_on_page
                .or(current.sub_hwid_manual_import_on_page);
            if !complete_options(&options) {
                let path = format!("{SETTINGS_ROOT}/all");
                return Err(Error::Decode {
                    method: Method::POST,
                    url: Box::new(self.client.endpoint(&path)?),
                    source: serde::de::Error::custom("incomplete panel preferences"),
                });
            }
        }
        self.post_empty(
            "update",
            Some(&Body {
                base: update,
                extra: &options,
            }),
        )
        .await
    }
}

fn complete_options(options: &crate::PanelOptions) -> bool {
    options.client_traffic_alert_mb.is_some()
        && options.client_traffic_alert_minutes.is_some()
        && options.inbound_list_order.is_some()
        && options.sub_hwid_manual_import_on_page.is_some()
}
