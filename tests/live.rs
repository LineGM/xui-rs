//! Opt-in integration tests against a real disposable 3x-ui v3.13.0 panel.

use std::{collections::BTreeSet, env, error::Error as StdError, io, time::Duration};

use serde_json::json;
use xui_rs::{
    ApiTokenCreateRequest, ApiTokenScope, Client, ErrorKind, InboundConfig, InboundProtocol,
    LoginRequest, OpenApiDocument, ServerStatus, SubscriptionBalancerInput,
    SubscriptionBalancerStrategy,
};

type TestResult<T = ()> = Result<T, Box<dyn StdError + Send + Sync>>;

struct LiveConfig {
    base_url: String,
    username: String,
    password: String,
    expected_version: String,
}

impl LiveConfig {
    fn from_env() -> TestResult<Self> {
        Ok(Self {
            base_url: env::var("XUI_LIVE_BASE_URL")?,
            username: env::var("XUI_LIVE_USERNAME")?,
            password: env::var("XUI_LIVE_PASSWORD")?,
            expected_version: env::var("XUI_LIVE_EXPECTED_VERSION")?,
        })
    }

    fn client(&self) -> TestResult<Client> {
        Ok(Client::new(&self.base_url)?)
    }

    async fn authenticated_client(&self) -> TestResult<Client> {
        let client = self.client()?;
        client
            .auth()
            .login(LoginRequest::new(&self.username, &self.password))
            .await?;
        Ok(client)
    }
}

fn require(condition: bool, message: impl Into<String>) -> TestResult {
    if condition {
        Ok(())
    } else {
        Err(io::Error::other(message.into()).into())
    }
}

fn normalized_version(version: &str) -> &str {
    version.strip_prefix('v').unwrap_or(version)
}

async fn wait_for_server_status(client: &Client) -> TestResult<ServerStatus> {
    for _ in 0..30 {
        match client.server().status().await {
            Ok(status) => return Ok(status),
            Err(error) if error.kind() == ErrorKind::MissingObject => {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Err(error) => return Err(error.into()),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "3x-ui server status cache did not become ready within 30 seconds",
    )
    .into())
}

/// Checks cookie login, typed HTTP responses, the live API contract, WebSocket status, and logout.
/// Requires an explicitly configured real panel and remains ignored in ordinary test runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires XUI_LIVE_* credentials for a real 3x-ui v3.13.0 panel"]
async fn live_cookie_http_and_websocket_smoke() -> TestResult {
    let config = LiveConfig::from_env()?;
    let client = config.client()?;

    let csrf = client.auth().csrf_token().await?;
    require(
        !csrf.expose().is_empty(),
        "panel returned an empty CSRF token",
    )?;
    require(
        !client.auth().is_two_factor_enabled().await?,
        "the isolated live-test account unexpectedly requires two-factor authentication",
    )?;

    client
        .auth()
        .login(LoginRequest::new(&config.username, &config.password))
        .await?;

    require(
        csrf.expose() != client.auth().csrf_token().await?.expose(),
        "login did not rotate the pre-authentication CSRF token",
    )?;
    client.server().network_interfaces().await?;
    client
        .server()
        .overview_history(xui_rs::HistoryBucket::Minutes5)
        .await?;
    client.inbounds().amneziawg_kernel_readiness().await?;
    client.hosts().raw().await?;
    client.reality_watch().list().await?;

    let settings = client.settings().all().await?;
    require(
        settings.settings.web.web_base_path == client.base_url().path(),
        "runtime web base path differs from the SDK base URL",
    )?;
    let xray_settings = client.xray_settings().settings().await?;
    require(
        !xray_settings.geodata_sources.is_empty(),
        "tagged panel did not return its standard geodata presets",
    )?;

    let status = wait_for_server_status(&client).await?;
    check_panel_reads(&client).await?;
    require(
        normalized_version(&status.panel_version) == normalized_version(&config.expected_version),
        format!(
            "expected panel {}, got {}",
            config.expected_version, status.panel_version
        ),
    )?;

    let runtime_openapi = client.panel().openapi().await?;
    let vendored_value: serde_json::Value = serde_json::from_str(json_include())?;
    let vendored_openapi = OpenApiDocument::from(vendored_value);
    require(
        runtime_openapi.version() == vendored_openapi.version(),
        "runtime and vendored OpenAPI versions differ",
    )?;
    let runtime_operations = http_operations(&runtime_openapi);
    let mut expected_operations = http_operations(&vendored_openapi);
    expected_operations.extend(source_only_panel_operations()?);
    require(
        runtime_operations == expected_operations,
        format!(
            "runtime OpenAPI operation set differs from the tagged contract; missing: {:?}; \
             unexpected: {:?}",
            expected_operations
                .difference(&runtime_operations)
                .collect::<Vec<_>>(),
            runtime_operations
                .difference(&expected_operations)
                .collect::<Vec<_>>()
        ),
    )?;

    let inbounds = client.inbounds().list().await?;
    let slim = client.inbounds().list_slim().await?;
    require(
        inbounds.len() == slim.len(),
        "full and slim inbound lists have different lengths",
    )?;

    check_websocket_status(&client, &config.expected_version).await?;

    client.auth().logout().await?;
    let error = client
        .server()
        .status()
        .await
        .expect_err("logout must invalidate the protected cookie session");
    require(
        error.kind() == ErrorKind::Unauthorized,
        format!("protected request after logout failed as {}", error.kind()),
    )
}

/// Exercises token revocation and inbound/balancer mutations on an explicitly disposable panel.
/// Attempts cleanup of created resources even when the operation checks fail.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires XUI_LIVE_ALLOW_MUTATION=1 and a disposable 3x-ui v3.13.0 panel"]
async fn live_token_and_inbound_round_trip_with_cleanup() -> TestResult {
    require(
        env::var("XUI_LIVE_ALLOW_MUTATION").as_deref() == Ok("1"),
        "refusing to mutate a panel without XUI_LIVE_ALLOW_MUTATION=1",
    )?;
    let config = LiveConfig::from_env()?;
    let client = config.authenticated_client().await?;

    let token_name = format!("xui-rs-live-{}", std::process::id());
    let created_token = client
        .settings()
        .create_api_token(&ApiTokenCreateRequest::new(&token_name))
        .await?;
    let token_id = created_token.id;
    let mut inbound_id = None;
    let mut balancer_id = None;

    let operation_result: TestResult = async {
        require(
            created_token.name == token_name && created_token.enabled,
            "created API token metadata is inconsistent",
        )?;
        let tokens = client.settings().api_tokens().await?;
        require(
            tokens.iter().any(|token| token.id == token_id),
            "created API token was not returned by the list endpoint",
        )?;

        let bearer = Client::builder(&config.base_url)?
            .bearer_token(created_token.token)
            .node_push(xui_rs::NodeConfigEncoding::Zstd)
            .build()?;
        bearer.settings().all().await?;
        wait_for_server_status(&bearer).await?;
        check_disabled_token(&client, &bearer, token_id).await?;
        check_peer_identity(&bearer, false).await?;

        let inbound = live_inbound_config();

        let created = client.inbounds().create(&inbound).await?;
        inbound_id = Some(created.id);
        require(
            created.config.remark == inbound.remark && !created.config.enable,
            "created inbound differs from the requested disabled configuration",
        )?;

        let fetched = client.inbounds().get(created.id).await?;
        require(fetched.id == created.id, "inbound get returned another row")?;
        check_inbound_lists(&client, created.id).await?;
        check_inbound_option(&client, created.id).await?;
        check_revisioned_snapshot(&client, created.id).await?;
        check_live_client_update(&bearer, created.id).await?;
        client.inbounds().all_links().await?;

        check_weighted_balancer_and_sort(&client, created.id, &mut balancer_id).await?;

        let mut update = fetched.to_config();
        update.remark.push_str("-updated");
        let updated = client.inbounds().update(created.id, &update).await?;
        require(
            updated.config.remark == update.remark,
            "updated inbound remark was not persisted",
        )?;
        client.inbounds().set_enabled(created.id, false).await?;
        client.inbounds().reset_traffic(created.id).await?;
        Ok(())
    }
    .await;

    let balancer_cleanup = match balancer_id {
        Some(id) => client
            .subscription_balancers()
            .delete(id)
            .await
            .map_err(Into::into),
        None => Ok(()),
    };
    let inbound_cleanup = match inbound_id {
        Some(id) => client
            .inbounds()
            .delete(id)
            .await
            .map(|_| ())
            .map_err(Into::into),
        None => Ok(()),
    };
    let token_cleanup = client
        .settings()
        .delete_api_token(token_id, ApiTokenScope::Admin)
        .await
        .map_err(Into::into);

    operation_result
        .and(balancer_cleanup)
        .and(inbound_cleanup)
        .and(token_cleanup)
}

async fn check_inbound_lists(client: &Client, inbound_id: i64) -> TestResult {
    require(
        client
            .inbounds()
            .list()
            .await?
            .iter()
            .any(|item| item.id == inbound_id),
        "created inbound is absent from the full list",
    )?;
    require(
        client
            .inbounds()
            .list_slim()
            .await?
            .iter()
            .any(|item| item.id == inbound_id),
        "created inbound is absent from the slim list",
    )?;
    Ok(())
}

async fn check_revisioned_snapshot(client: &Client, inbound_id: i64) -> TestResult {
    let api = client.inbounds();
    let info = api.info(inbound_id, 1).await?;
    require(
        info.inbound.is_some_and(|row| row.id == inbound_id),
        "missing inbound details",
    )?;
    let split = api.traffic_snapshot_parts(None, None, true).await?;
    let refs = split
        .structure
        .and_then(|s| s.inbound_refs)
        .unwrap_or_default();
    let reference = refs
        .iter()
        .find(|r| r.id == inbound_id)
        .ok_or("missing topology reference")?;
    api.traffic_snapshot_part(reference).await?;
    let full = client.inbounds().traffic_snapshot(None).await?;
    require(full.version == 1, "unknown node snapshot version")?;
    require(
        full.structure.as_ref().is_some_and(|structure| {
            structure
                .inbounds
                .iter()
                .any(|inbound| inbound.id == inbound_id)
        }),
        "full node snapshot must contain the newly created inbound",
    )?;
    let unchanged = client
        .inbounds()
        .traffic_snapshot(Some(&full.revision))
        .await?;
    require(
        unchanged.revision == full.revision && unchanged.structure.is_none(),
        "matching revision must omit structure and retain the revision",
    )
}

async fn check_live_client_update(client: &Client, inbound_id: i64) -> TestResult {
    let api = client.clients();
    let email = format!("live-client-{}", std::process::id());
    let sub_id = format!("livesub{}", std::process::id());
    let mut config = xui_rs::ClientConfig::new(&email);
    config.sub_id.clone_from(&sub_id);
    config.total_gb = 10_000_000;
    api.create(&xui_rs::ClientCreateRequest::new(config, vec![inbound_id]))
        .await?;
    let verified = async {
        let suggestions = api.user_suggestions(&email).await?;
        require(
            suggestions.emails.contains(&email),
            "client missing from suggestions",
        )?;
        let identities = api.lookup_sub_links(std::slice::from_ref(&email)).await?;
        require(
            identities
                .iter()
                .any(|entry| entry.email == email && entry.sub_id == sub_id),
            "missing subscription identity",
        )?;
        let scope = api.freeze_detach(inbound_id).await?;
        api.detach_candidates(inbound_id, 1, &email, Some(&scope.scope_token))
            .await?;
        let comment = "partial update ".repeat(128);
        let patch = xui_rs::ClientPatch {
            comment: Some(comment.clone()),
            ..Default::default()
        };
        api.patch(&email, &patch).await?;
        let results = api.get_by_subscription_id(&sub_id).await?;
        require(
            results.len() == 1,
            "subscription lookup did not return one matching client",
        )?;
        let details = &results[0];
        require(
            details.client.comment == comment && details.client.total_gb == 10_000_000,
            "partial client update changed an omitted quota or lost the new comment",
        )?;
        check_live_external_link_round_trip(api, &email).await?;
        let usage = api.usage_history(&email).await?;
        require(
            usage.email == email,
            "usage history returned a different client",
        )?;
        let page = api
            .attach_candidates(&xui_rs::AttachCandidateRequest {
                source_id: Some(inbound_id),
                inbound_ids: vec![inbound_id],
                ..Default::default()
            })
            .await;
        require(
            page.is_err(),
            "panel unexpectedly accepted the source itself as the only target",
        )?;
        api.renewal_preview(&xui_rs::ClientRenewalPreviewRequest::default())
            .await?;
        Ok(())
    }
    .await;
    let cleanup = api.delete(&email, false).await.map_err(Into::into);
    verified.and(cleanup)
}

async fn check_live_external_link_round_trip(
    api: xui_rs::ClientsApi<'_>,
    email: &str,
) -> TestResult {
    let link = xui_rs::ClientExternalLinkInput {
        kind: xui_rs::ClientExternalLinkKind::Subscription,
        value: "https://example.test/disabled-subscription".into(),
        remark: "SDK live link".into(),
        enable: Some(false),
        expiry_time: Some(2_000_000_000_000),
        name_prefix: Some("sdk-".into()),
    };
    let appended = api
        .bulk_append_external_links(&[email], std::slice::from_ref(&link))
        .await?;
    require(
        appended
            .external_links
            .is_some_and(|result| result.added == 1),
        "bulk external link append did not report the new row",
    )?;
    let details = api.get(email).await?;
    let inputs = details
        .external_links
        .iter()
        .map(xui_rs::ClientExternalLink::to_input)
        .collect::<Vec<_>>();
    require(
        inputs == [link],
        "the stored external link controls differ from the appended input",
    )?;
    api.set_external_links(email, &inputs).await?;
    let replaced = api.get(email).await?;
    require(
        replaced
            .external_links
            .iter()
            .map(xui_rs::ClientExternalLink::to_input)
            .eq(inputs),
        "replacing the external links changed their saved controls",
    )
}

/// Exercises actual `WireGuard` peer writes on a disabled disposable inbound.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires XUI_LIVE_ALLOW_MUTATION=1 and a disposable 3x-ui v3.13.0 panel"]
async fn live_wireguard_device_lifecycle() -> TestResult {
    use base64::{Engine as _, engine::general_purpose::STANDARD};

    require(
        env::var("XUI_LIVE_ALLOW_MUTATION").as_deref() == Ok("1"),
        "requires a disposable panel",
    )?;
    let client = LiveConfig::from_env()?.authenticated_client().await?;
    let mut inbound = InboundConfig::new(InboundProtocol::Wireguard, 24_081);
    inbound.enable = false;
    inbound.remark = "SDK live WireGuard".into();
    inbound.settings = json!({
        "mtu": 1420,
        "secretKey": STANDARD.encode([1; 32]),
        "clients": [],
        "peers": [],
        "noKernelTun": true,
        "subnetIp": "10.0.0.0",
        "subnetCidr": 24
    });
    let inbound = client.inbounds().create(&inbound).await?;
    let email = "sdk-live-wireguard";
    let outcome = check_wireguard_devices(&client, inbound.id, email).await;
    let client_cleanup = client
        .clients()
        .delete(email, false)
        .await
        .map_err(Into::into);
    let inbound_cleanup = client
        .inbounds()
        .delete(inbound.id)
        .await
        .map(|_| ())
        .map_err(Into::into);
    outcome.and(client_cleanup).and(inbound_cleanup)
}

async fn check_wireguard_devices(client: &Client, inbound_id: i64, email: &str) -> TestResult {
    let clients = client.clients();
    clients
        .create(&xui_rs::ClientCreateRequest::new(
            xui_rs::ClientConfig::new(email),
            vec![inbound_id],
        ))
        .await?;
    let updated = clients.set_wireguard_device_limit(email, 3).await?;
    require(
        updated.limit == 3,
        "the panel did not persist the WireGuard device limit",
    )?;
    let added = clients.add_wireguard_device(email, "test phone").await?;
    let device = added
        .inbounds
        .iter()
        .flat_map(|inbound| &inbound.devices)
        .find(|device| device.name == "test phone")
        .ok_or_else(|| io::Error::other("new WireGuard peer was omitted from the response"))?;
    require(
        !device.private_key.is_empty() && !device.allowed_ips.is_empty(),
        "the panel did not allocate a key or address for the WireGuard peer",
    )?;
    let patched = clients
        .update_wireguard_device(
            email,
            &device.id,
            &xui_rs::WireGuardDevicePatch {
                name: Some("test laptop".into()),
                enable: Some(false),
            },
        )
        .await?;
    require(
        patched
            .inbounds
            .iter()
            .flat_map(|inbound| &inbound.devices)
            .any(|peer| peer.id == device.id && !peer.enable && peer.name == "test laptop"),
        "the WireGuard peer edit was not persisted",
    )?;
    clients.delete_wireguard_device(email, &device.id).await?;
    let remaining = clients.wireguard_devices(email).await?;
    require(
        remaining
            .inbounds
            .iter()
            .flat_map(|inbound| &inbound.devices)
            .all(|peer| peer.id != device.id),
        "the deleted WireGuard peer still appears",
    )
}

/// A base settings replacement must leave configured alert thresholds and preferences intact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires XUI_LIVE_ALLOW_MUTATION=1 and a disposable 3x-ui v3.13.0 panel"]
async fn live_settings_update_preserves_extended_preferences() -> TestResult {
    require(
        env::var("XUI_LIVE_ALLOW_MUTATION").as_deref() == Ok("1"),
        "requires a disposable panel",
    )?;
    let config = LiveConfig::from_env()?;
    let client = config.authenticated_client().await?;
    let api = client.settings();
    let original = api.all_detailed().await?;
    let base = xui_rs::PanelSettingsUpdate::new(original.view.settings);
    let mut options = original.options.clone();
    options.client_traffic_alert_mb = Some(4096);
    options.client_traffic_alert_minutes = Some(45);
    options.inbound_list_order = Some("remark".into());
    options.sub_hwid_manual_import_on_page = Some(true);
    api.update_detailed(&base, &options).await?;

    let outcome = async {
        let mut settings = api.all().await?.settings;
        let page_size = settings.display.page_size;
        let size = if page_size == 50 { 100 } else { 50 };
        settings.display.page_size = size;
        let update = xui_rs::PanelSettingsUpdate::new(settings);
        api.update(&update).await?;
        let saved = api.all_detailed().await?;
        require(
            saved.view.settings.display.page_size == size
                && saved.options.client_traffic_alert_mb == Some(4096)
                && saved.options.client_traffic_alert_minutes == Some(45)
                && saved.options.inbound_list_order.as_deref() == Some("remark")
                && saved.options.sub_hwid_manual_import_on_page == Some(true),
            "saving the page size changed extended preferences",
        )
    }
    .await;
    let restored = api.update_detailed(&base, &original.options).await;
    outcome.and(restored.map_err(Into::into))
}

/// Confirms scope restrictions and stateless MCP on a disposable panel.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires XUI_LIVE_ALLOW_MUTATION=1 and a disposable 3x-ui v3.13.0 panel"]
async fn live_scoped_tokens_and_mcp() -> TestResult {
    require(
        env::var("XUI_LIVE_ALLOW_MUTATION").as_deref() == Ok("1"),
        "requires a disposable panel",
    )?;
    let config = LiveConfig::from_env()?;
    let client = config.authenticated_client().await?;
    let details = client.settings().all_detailed().await?;
    let mut settings = details.view.settings;
    let original_mcp_enabled = settings.security.mcp_enable;
    if !original_mcp_enabled {
        require(
            client.mcp().probe_get().await?.as_u16() == 404,
            "disabled MCP GET must return 404",
        )?;
    }
    settings.security.mcp_enable = true;
    client
        .settings()
        .update_detailed(
            &xui_rs::PanelSettingsUpdate::new(settings.clone()),
            &details.options,
        )
        .await?;

    let outcome = async {
        check_anonymous_mcp(&config.client()?).await?;
        let mcp = client.mcp().with_toolsets(&[xui_rs::McpToolset::Server]);
        require(
            mcp.probe_get().await?.as_u16() == 405,
            "enabled MCP GET must return 405",
        )?;
        let init = mcp
            .initialize(&xui_rs::McpImplementation {
                name: "xui-rs-live".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                title: None,
            })
            .await?;
        let xui_rs::McpResponse::Success { result } = init else {
            return Err(io::Error::other("MCP initialization was rejected").into());
        };
        require(
            result.server_info.name == "3x-ui",
            "unexpected MCP implementation",
        )?;
        mcp.initialized().await?;
        let xui_rs::McpResponse::Success { result } = mcp.list_tools(None).await? else {
            return Err(io::Error::other("MCP tool discovery was rejected").into());
        };
        require(
            result.tools.iter().any(|tool| tool.name == "call_api"),
            "missing MCP call_api tool",
        )?;
        require(
            result.tools.iter().all(|tool| tool.name != "list_clients"),
            "MCP ignored toolsets filter",
        )?;
        let xui_rs::McpResponse::Success { result } =
            mcp.call_tool("get_server_status", &json!({})).await?
        else {
            return Err(
                io::Error::other("MCP server status tool returned a JSON-RPC error").into(),
            );
        };
        let [xui_rs::McpContent::Text { text }] = result.content.as_slice() else {
            return Err(io::Error::other("MCP server status tool omitted its text block").into());
        };
        let status: ServerStatus = serde_json::from_str(text)?;
        require(
            !result.is_error
                && normalized_version(&status.panel_version)
                    == normalized_version(&config.expected_version),
            "MCP server status did not report the tagged running panel",
        )?;
        for scope in [
            ApiTokenScope::Monitor,
            ApiTokenScope::NodeSync,
            ApiTokenScope::NodeAdmin,
        ] {
            check_live_token_scope(&client, &config, scope).await?;
        }
        Ok(())
    }
    .await;

    settings.security.mcp_enable = original_mcp_enabled;
    let restored = client
        .settings()
        .update_detailed(
            &xui_rs::PanelSettingsUpdate::new(settings),
            &details.options,
        )
        .await
        .map_err(Into::into);
    outcome.and(restored)
}

async fn check_anonymous_mcp(client: &Client) -> TestResult {
    let rejected = client.mcp().probe_get().await;
    require(
        rejected.is_err_and(|error| error.kind() == ErrorKind::Unauthorized),
        "an unauthenticated SDK request with the XHR header must return 401",
    )?;
    let bare = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()?
        .get(client.base_url().join("panel/api/mcp")?)
        .send()
        .await?;
    require(
        bare.status() == reqwest::StatusCode::NOT_FOUND,
        "a bare anonymous GET must not reveal that MCP is enabled",
    )
}

async fn check_live_token_scope(
    client: &Client,
    config: &LiveConfig,
    scope: ApiTokenScope,
) -> TestResult {
    let mut request = ApiTokenCreateRequest::new(format!("scope-{scope:?}"));
    request.scope = scope;
    let created = client.settings().create_api_token(&request).await?;
    let outcome = async {
        require(
            created.scope == scope,
            "token creation lost the requested scope",
        )?;
        let scoped = Client::builder(&config.base_url)?
            .bearer_token(created.token)
            .build()?;
        scoped.server().status().await?;
        let capabilities = scoped.nodes().capabilities().await?;
        require(
            capabilities.contains(&xui_rs::NodeCapability::Zstd)
                && capabilities.contains(&xui_rs::NodeCapability::TrafficSnapshotV1),
            "panel did not advertise its node transport capabilities",
        )?;
        check_peer_identity(&scoped, scope != ApiTokenScope::Monitor).await?;
        if scope == ApiTokenScope::NodeSync {
            // No peer or coordinator is supplied. Authorization precedes body validation.
            let request = xui_rs::InboundMovePeerRequest::default();
            let enrollment = scoped.inbound_move_peer().enroll(&request).await;
            require(
                enrollment.is_err_and(|error| error.kind() == ErrorKind::Forbidden),
                "node-sync must not authorize peer enrollment",
            )?;
        }
        let snapshot = scoped.inbounds().traffic_snapshot(None).await;
        if scope == ApiTokenScope::Monitor {
            require(
                snapshot.is_err_and(|error| error.kind() == ErrorKind::Forbidden),
                "monitor token accessed a node snapshot",
            )?;
            scoped
                .server()
                .overview_history(xui_rs::HistoryBucket::Minutes5)
                .await?;
        } else {
            snapshot?;
        }
        let mcp = scoped.mcp().list_tools(None).await;
        require(
            mcp.is_err_and(|error| error.kind() == ErrorKind::Forbidden),
            "restricted token accessed MCP",
        )
    }
    .await;
    outcome.and(
        client
            .settings()
            .delete_api_token(created.id, scope)
            .await
            .map_err(Into::into),
    )
}

/// Verifies that a newly created inbound appears in the panel option list.
async fn check_inbound_option(client: &Client, inbound_id: i64) -> TestResult {
    require(
        client
            .inbounds()
            .options()
            .await?
            .iter()
            .any(|item| item.id == inbound_id),
        "created inbound is absent from options",
    )?;
    Ok(())
}

/// Waits at most 30 seconds for a timestamped status event with the expected panel version.
/// Closes the stream after validation and verifies its local closed state.
async fn check_websocket_status(client: &Client, expected_version: &str) -> TestResult {
    let mut events = client.events().connect().await?;
    tokio::time::timeout(Duration::from_secs(30), async {
        while let Some(event) = events.next_event().await? {
            if let xui_rs::PanelEventKind::Status(status) = event.kind {
                require(
                    event.timestamp_ms > 0,
                    "WebSocket envelope has no timestamp",
                )?;
                return require(
                    normalized_version(&status.panel_version)
                        == normalized_version(expected_version),
                    "WebSocket status did not decode the tagged panel version",
                );
            }
        }
        Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "WebSocket closed before status",
        )
        .into())
    })
    .await??;
    events.close().await?;
    require(events.is_closed(), "WebSocket did not close locally")
}

/// Disables an API token, checks for HTTP 401, then re-enables it and verifies access.
async fn check_disabled_token(client: &Client, bearer: &Client, token_id: i64) -> TestResult {
    client
        .settings()
        .set_api_token_enabled(token_id, ApiTokenScope::Admin, false)
        .await?;
    let error = bearer
        .settings()
        .all()
        .await
        .expect_err("disabled token must be rejected");
    require(
        error.kind() == ErrorKind::Unauthorized,
        "disabled token did not return HTTP 401",
    )?;
    client
        .settings()
        .set_api_token_enabled(token_id, ApiTokenScope::Admin, true)
        .await?;
    bearer.settings().all().await?;
    Ok(())
}

/// Checks fractional balancer weights across create, update, and list, plus negative inbound sorting.
/// Records the created balancer ID immediately so the caller can clean up after a failure.
async fn check_weighted_balancer_and_sort(
    client: &Client,
    inbound_id: i64,
    balancer_id: &mut Option<i64>,
) -> TestResult {
    let mut balancer = SubscriptionBalancerInput::new("xui-rs-live-weights", vec![inbound_id]);
    balancer.strategy = SubscriptionBalancerStrategy::LeastLoad;
    balancer.member_weights.insert(inbound_id, 0.5);
    let weighted = client.subscription_balancers().create(&balancer).await?;
    *balancer_id = Some(weighted.id);
    require(
        weighted.member_weights == balancer.member_weights,
        "created balancer lost fractional member weights",
    )?;
    balancer.member_weights.insert(inbound_id, 1.25);
    let weighted = client
        .subscription_balancers()
        .update(weighted.id, &balancer)
        .await?;
    require(
        weighted.member_weights == balancer.member_weights,
        "updated balancer lost fractional member weights",
    )?;
    require(
        client
            .subscription_balancers()
            .list()
            .await?
            .iter()
            .any(|item| item.id == weighted.id && item.member_weights == balancer.member_weights),
        "listed balancer differs from the stored weighted configuration",
    )?;
    client
        .inbounds()
        .set_subscription_sort_index(inbound_id, -2)
        .await?;
    require(
        client
            .inbounds()
            .get(inbound_id)
            .await?
            .config
            .sub_sort_index
            == -2,
        "negative subscription sort index was not preserved",
    )?;

    Ok(())
}

/// Returns the embedded `OpenAPI` snapshot used to compare the live panel with the supported release.
fn json_include() -> &'static str {
    include_str!("../spec/3x-ui-v3.13.0.openapi.json")
}

fn live_inbound_config() -> InboundConfig {
    let mut inbound = InboundConfig::new(InboundProtocol::Vless, 24_080);
    inbound.enable = false;
    inbound.remark = format!("xui-rs-live-{}", std::process::id());
    inbound.settings = json!({
        "clients": [],
        "decryption": "none",
        "fallbacks": []
    });
    inbound.stream_settings = json!({
        "network": "tcp",
        "security": "none",
        "tcpSettings": {
            "acceptProxyProtocol": false,
            "header": { "type": "none" }
        }
    });
    inbound.sniffing = json!({
        "enabled": false,
        "destOverride": [],
        "metadataOnly": false,
        "routeOnly": false
    });
    inbound
}

fn http_operations(document: &OpenApiDocument) -> BTreeSet<String> {
    const METHODS: &[&str] = &[
        "get", "head", "post", "put", "patch", "delete", "options", "trace",
    ];
    document
        .as_value()
        .get("paths")
        .and_then(serde_json::Value::as_object)
        .into_iter()
        .flat_map(|paths| paths.iter())
        .flat_map(|(path, item)| {
            METHODS
                .iter()
                .filter(|method| item.get(**method).is_some())
                .map(move |method| format!("{method} {}", normalized_path_template(path)))
        })
        .collect()
}

/// Collects panel operations present in Go-router snapshots but absent from `OpenAPI`.
/// Normalizes route parameters so they can be compared with the live API document.
fn source_only_panel_operations() -> TestResult<BTreeSet<String>> {
    const ROUTE_SNAPSHOTS: &[&str] = &[
        include_str!("../spec/3x-ui-v3.13.0.clients-routes.json"),
        include_str!("../spec/3x-ui-v3.13.0.hosts-routes.json"),
        include_str!("../spec/3x-ui-v3.13.0.inbounds-routes.json"),
        include_str!("../spec/3x-ui-v3.13.0.remaining-http-routes.json"),
        include_str!("../spec/3x-ui-v3.13.0.server-routes.json"),
        include_str!("../spec/3x-ui-v3.13.0.settings-routes.json"),
        include_str!("../spec/3x-ui-v3.13.0.subscription-balancers-routes.json"),
    ];
    let mut operations = BTreeSet::new();
    for snapshot in ROUTE_SNAPSHOTS {
        let document: serde_json::Value = serde_json::from_str(snapshot)?;
        for route in document["routes"].as_array().into_iter().flatten() {
            if route["openapi"] == false {
                let path = route["path"].as_str().unwrap_or_default();
                let method = route["method"].as_str().unwrap_or_default();
                if path.starts_with("/panel/") {
                    operations.insert(format!("{method} {}", normalized_path_template(path)));
                }
            }
        }
    }
    Ok(operations)
}

fn normalized_path_template(path: &str) -> String {
    path.split('/')
        .map(|segment| {
            if segment.starts_with('{') && segment.ends_with('}') {
                "{}"
            } else {
                segment
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

async fn check_panel_reads(client: &Client) -> TestResult {
    client.server().sample().await?;
    client.inbounds().catalog().await?;
    client.inbounds().summary().await?;
    client.nodes().overview().await?;
    client.nodes().routing().await?;
    client.xray_settings().master_routing().await?;
    client.xray_settings().openvpn_status().await?;
    client.settings().all_detailed().await?;
    client.clients().unattached_audit(0, 10, true).await?;
    client.subscription_balancers().list_detailed().await?;
    Ok(())
}

async fn check_peer_identity(client: &Client, allowed: bool) -> TestResult {
    let identity = client.inbound_move_peer().identity().await;
    if allowed {
        require(!identity?.guid.is_empty(), "peer GUID was empty")
    } else {
        require(
            identity.is_err_and(|error| error.kind() == ErrorKind::Forbidden),
            "non-peer credential accessed the move protocol",
        )
    }
}
