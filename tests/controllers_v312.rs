//! Runtime-shaped fixtures for operations introduced in 3x-ui v3.12.0.

use std::fmt::Write as _;

use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, Request, ResponseTemplate,
    matchers::{body_json, header, headers, method, path, query_param},
};
use xui_rs::{
    AttachCandidateRequest, AttachSelection, Client, ClientPatch, HwidRejection, McpResponse,
    NodeCapability, NodeConfigEncoding, RealityWatchConfig, SubscriptionClient,
    WireGuardDevicePatch,
};

fn client(server: &MockServer) -> Client {
    Client::builder(format!("{}/private/", server.uri()))
        .unwrap()
        .bearer_token("api-test")
        .build()
        .unwrap()
}

fn response(obj: Value) -> ResponseTemplate {
    #[derive(serde::Serialize)]
    struct Envelope {
        success: bool,
        obj: Value,
    }
    ResponseTemplate::new(200).set_body_json(Envelope { success: true, obj })
}

#[tokio::test]
async fn wireguard_device_operations_use_the_query_email_and_return_inbound_groups() {
    let server = MockServer::start().await;
    let email = "alice+test@example.com";
    let body = json!({
        "limit": 4,
        "inbounds":[{"inboundId": 2, "devices": [{
            "id": "peer-2", "name": "phone", "enable": false, "privateKey": "private-wireguard",
            "publicKey": "public-wireguard", "preSharedKey": "private-psk", "allowedIPs": ["10.0.0.4/32"]
        }]}]
    });

    for (verb, route, payload) in [
        ("GET", "wireguardDevices", None),
        ("POST", "wireguardDevices", Some(json!({"name":"phone"}))),
        ("PUT", "wireguardDevices/limit", Some(json!({"limit":4}))),
        (
            "PATCH",
            "wireguardDevices/peer%2D2",
            Some(json!({"enable":false})),
        ),
        ("DELETE", "wireguardDevices/peer%2D2", None),
    ] {
        let mock = Mock::given(method(verb))
            .and(path(format!("/private/panel/api/clients/{route}")))
            .and(query_param("email", email))
            .and(header("authorization", "Bearer api-test"));
        let mock = if let Some(payload) = payload {
            mock.and(body_json(payload))
        } else {
            mock
        };
        mock.respond_with(response(body.clone()))
            .expect(1)
            .mount(&server)
            .await;
    }

    let client = client(&server);
    let api = client.clients();
    let result = api.wireguard_devices(email).await.unwrap();
    let device = &result.inbounds[0].devices[0];
    assert_eq!(device.private_key, "private-wireguard");
    assert!(!format!("{result:?}").contains("private-"));
    api.add_wireguard_device(email, "phone").await.unwrap();
    api.set_wireguard_device_limit(email, 4).await.unwrap();
    api.update_wireguard_device(
        email,
        "peer-2",
        &WireGuardDevicePatch {
            enable: Some(false),
            name: None,
        },
    )
    .await
    .unwrap();
    api.delete_wireguard_device(email, "peer-2").await.unwrap();
}

#[tokio::test]
async fn attachment_jobs_use_the_source_contract() {
    let server = MockServer::start().await;
    Mock::given(method("GET")).and(path("/private/panel/api/clients/attachCandidates"))
        .and(query_param("inboundIds", "31,32"))
        .and(query_param("freeze", "true"))
        .respond_with(response(json!({"items":[], "total":0, "eligible":0, "groups":[], "maxId":1, "scopeToken":"1.hash"})))
        .expect(1).mount(&server).await;
    Mock::given(method("POST")).and(path("/private/panel/api/clients/bulkAttach"))
        .and(body_json(json!({"inboundIds":[31,32], "selection":{"mode":"allMatching","scopeToken":"1.hash","excludedClientIds":[],"search":"","group":""}})))
        .respond_with(response(json!({"jobId":"test-job"}))).expect(1).mount(&server).await;
    Mock::given(method("GET"))
        .and(path("/private/panel/api/clients/bulkAttach/test%2Djob"))
        .respond_with(response(
            json!({"running":false, "result":{"attached":1,"skipped":0,"errors":0}}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let api = client.clients();
    let page = api
        .attach_candidates(&AttachCandidateRequest {
            inbound_ids: vec![31, 32],
            freeze: true,
            ..Default::default()
        })
        .await
        .unwrap();
    let selection = AttachSelection::AllMatching {
        source_id: None,
        scope_token: page.scope_token.unwrap(),
        excluded_client_ids: vec![],
        search: String::new(),
        group: String::new(),
    };
    let job = api.start_bulk_attach(&[31, 32], &selection).await.unwrap();
    let status = api.bulk_attach_status(&job.job_id).await.unwrap();
    assert_eq!(status.result.unwrap().attached, 1);
}

#[tokio::test]
async fn client_dot_segment_update_requires_a_replacement_email() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/private/panel/api/clients/get"))
        .and(query_param("email", ".."))
        .respond_with(response(json!({"client":{"email":".."},"usedTraffic":0})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/clients/update"))
        .and(query_param("email", ".."))
        .and(body_json(json!({"enable":false})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success":false, "msg":"client email must not be '.' or '..'", "obj":null
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/clients/update"))
        .and(query_param("email", ".."))
        .and(query_param("inboundIds", "4"))
        .and(body_json(json!({
            "email":"renamed", "enable":false, "flow":"", "reverse":null, "clientHostRuleIds":[]
        })))
        .respond_with(response(Value::Null))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/clients/del"))
        .and(query_param("email", "."))
        .and(query_param("keepTraffic", "1"))
        .respond_with(response(Value::Null))
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    let api = client.clients();
    assert_eq!(api.get("..").await.unwrap().client.email, "..");
    let error = api
        .patch(
            "..",
            &ClientPatch {
                enable: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(error.kind(), xui_rs::ErrorKind::Api);
    api.patch_on_inbounds(
        "..",
        &ClientPatch {
            email: Some("renamed".into()),
            enable: Some(false),
            flow: Some(String::new()),
            reverse: Some(None),
            client_host_rule_ids: Some(vec![]),
            ..Default::default()
        },
        &[4],
    )
    .await
    .unwrap();
    api.delete(".", true).await.unwrap();
}

#[tokio::test]
async fn endpoints_without_dot_segment_aliases_reject_before_sending() {
    let server = MockServer::start().await;
    let client = client(&server);
    let api = client.clients();
    for name in [".", ".."] {
        for error in [
            api.get_by_subscription_id(name).await.unwrap_err(),
            api.usage_history(name).await.unwrap_err(),
            api.set_hwid_blocked(name, 3, true).await.unwrap_err(),
        ] {
            assert_eq!(error.kind(), xui_rs::ErrorKind::Configuration);
            assert!(error.to_string().contains("dot-only identifier"));
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn node_capabilities_and_checksummed_writes_follow_the_source_contract() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/private/panel/api/server/status"))
        .respond_with(
            response(json!({}))
                .insert_header("x-3x-node-caps", "zstd, wg-devices, future-capability"),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    assert_eq!(
        client.nodes().capabilities().await.unwrap(),
        [
            NodeCapability::Zstd,
            NodeCapability::WireGuardDevices,
            NodeCapability::Other("future-capability".into())
        ]
    );

    check_node_write(&server, &client, NodeConfigEncoding::Identity).await;
    #[cfg(feature = "node-zstd")]
    check_node_write(&server, &client, NodeConfigEncoding::Zstd).await;
}

async fn check_node_write(server: &MockServer, client: &Client, encoding: NodeConfigEncoding) {
    let node = Client::builder(client.base_url().as_str())
        .unwrap()
        .bearer_token("api-test")
        .node_push(encoding)
        .build()
        .unwrap();
    let comment = "test-comment ".repeat(128);
    let expected = comment.clone();
    Mock::given(method("POST"))
        .and(path("/private/panel/api/clients/update/alice"))
        .and(header("authorization", "Bearer api-test"))
        .and(header("x-3x-master-push", "1"))
        .and(move |request: &wiremock::Request| {
            use sha2::{Digest, Sha256};
            let coding = request.headers.get("content-encoding");
            let decoded = match encoding {
                NodeConfigEncoding::Identity if coding.is_none() => request.body.clone(),
                #[cfg(feature = "node-zstd")]
                NodeConfigEncoding::Zstd if coding.is_some_and(|value| value == "zstd") => {
                    let Ok(bytes) = zstd::bulk::decompress(&request.body, 8 << 20) else {
                        return false;
                    };
                    bytes
                }
                _ => return false,
            };
            let mut hash = String::new();
            for byte in Sha256::digest(&decoded) {
                write!(&mut hash, "{byte:02x}").unwrap();
            }
            request
                .headers
                .get("x-config-sha256")
                .is_some_and(|header| header == &hash)
                && serde_json::from_slice::<Value>(&decoded).unwrap()
                    == json!({"comment": expected})
        })
        .respond_with(response(Value::Null))
        .expect(1)
        .mount(server)
        .await;
    node.clients()
        .patch(
            "alice",
            &ClientPatch {
                comment: Some(comment),
                ..Default::default()
            },
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn reality_watch_and_public_sponsors_keep_their_distinct_wire_formats() {
    let server = MockServer::start().await;
    let config = RealityWatchConfig {
        auto: true,
        spares: vec!["spare.example:443".into()],
    };
    let status = json!({
        "inboundId":3, "auto":true, "spares":config.spares,
        "serverNames":null, "target":"old.example:443", "checkedAt":0,
        "ok":false, "fails":0, "events":null, "latencyMs":0, "reason":""
    });
    Mock::given(method("GET"))
        .and(path("/private/panel/api/realityWatch/list"))
        .respond_with(response(json!([status])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/private/panel/api/realityWatch/status/3"))
        .respond_with(response(status.clone()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/realityWatch/save/3"))
        .and(body_json(&config))
        .respond_with(response(status.clone()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/realityWatch/switch/3"))
        .and(body_json(json!({"target":"spare.example:443"})))
        .respond_with(response(status))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/realityWatch/test"))
        .and(body_json(json!({"target":"spare.example:443"})))
        .respond_with(response(
            json!({"target":"spare.example:443", "supported":true}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET")).and(path("/private/sponsors"))
        .and(|request: &wiremock::Request| !request.headers.contains_key("authorization"))
        .respond_with(response(json!({"sponsors":[{"id":"s","name":"Sponsor","title":null,"text":null,"link":"https://example.test","until":"2030-01-01T00:00:00Z"}]})))
        .expect(1).mount(&server).await;
    Mock::given(method("GET"))
        .and(path("/private/sponsors/logo/sponsor%2Epng"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_bytes(vec![1, 2, 3])
                .insert_header("content-type", "image/png"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    let watch = client.reality_watch();
    assert!(watch.list().await.unwrap()[0].events.is_empty());
    assert_eq!(watch.status(3).await.unwrap().config, config);
    watch.save(3, &config).await.unwrap();
    watch.switch_target(3, "spare.example:443").await.unwrap();
    watch.test_target("spare.example:443").await.unwrap();
    assert_eq!(client.panel().sponsors().await.unwrap().sponsors.len(), 1);
    let logo = client.panel().sponsor_logo("sponsor.png").await.unwrap();
    assert_eq!(logo.content_type.as_deref(), Some("image/png"));
    assert_eq!(logo.bytes, [1, 2, 3]);
}

#[tokio::test]
async fn subscription_rejection_and_rpc_errors_are_not_success_envelopes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/sub/private-subscription"))
        .respond_with(ResponseTemplate::new(404).insert_header("x-hwid-blocked", "true"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/mcp"))
        .and(body_json(
            json!({"jsonrpc":"2.0","id":1,"method":"ping","params":{}}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Unsupported"}}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    assert!(
        matches!(client.mcp().ping().await.unwrap(), McpResponse::Failure { error } if error.code == -32601)
    );
    let sub = SubscriptionClient::new(server.uri()).unwrap();
    let error = sub.raw("private-subscription").await.unwrap_err();
    assert!(matches!(
        error,
        xui_rs::Error::SubscriptionDeviceRejected {
            reason: HwidRejection::Blocked,
            ..
        }
    ));
    assert!(!format!("{error}").contains("private-subscription"));
}

#[test]
fn new_inbound_fragments_round_trip_protocol_settings() {
    let masque = xui_rs::MasqueInboundSettings {
        mtu: Some(1400),
        ..Default::default()
    };
    let value = serde_json::to_value(&masque).unwrap();
    assert_eq!(value["mtu"], 1400);
    assert_eq!(value["address"], json!(["10.14.0.1/24", "fd14::1/64"]));
    assert_eq!(
        serde_json::from_value::<xui_rs::MasqueInboundSettings>(value).unwrap(),
        masque
    );

    let tun = xui_rs::TunInboundSettings {
        auto_system_dns_to_gateway: Some(true),
        auto_system_wfp_block_leak: Some(vec!["tcp/443".into()]),
        ..Default::default()
    };
    let value = serde_json::to_value(tun).unwrap();
    assert_eq!(value["autoSystemWfpBlockLeak"], json!(["tcp/443"]));
    assert_eq!(value["autoSystemDnsToGateway"], true);

    let mtproto = xui_rs::MtprotoInboundSettings {
        pending_handshakes_max_per_ip: Some(12),
        prefer_ip: Some(xui_rs::MtprotoIpPreference::PreferIpv4),
        ..Default::default()
    };
    let value = serde_json::to_value(mtproto).unwrap();
    assert_eq!(value["pendingHandshakesMaxPerIp"], 12);
    assert_eq!(value["preferIp"], "prefer-ipv4");

    for destination in ["", "front.example", "192.0.2.3", "2001:db8::3"] {
        let wire = json!({"domainFronting":{"ip":destination}});
        let settings: xui_rs::MtprotoInboundSettings = serde_json::from_value(wire).unwrap();
        assert_eq!(
            settings.domain_fronting.as_ref().unwrap().ip.as_deref(),
            Some(destination)
        );
        assert_eq!(
            serde_json::to_value(settings).unwrap()["domainFronting"]["ip"],
            destination
        );
    }
}

#[tokio::test]
async fn mcp_discovers_tools_and_validates_replies() {
    use xui_rs::McpToolset::{Clients, Inbounds, Panel, Server};

    let server = MockServer::start().await;
    for (request, result) in [
        (
            "initialize",
            json!({
                "protocolVersion":"2025-11-25","capabilities":{"tools":{}},"serverInfo":{"name":"3x-ui","version":"3.12.0"}
            }),
        ),
        (
            "tools/list",
            json!({"tools":[{"name":"get_server_status","inputSchema":{"type":"object"}}]}),
        ),
        (
            "tools/call",
            json!({"content":[{"type":"text","text":"secret-output"}]}),
        ),
        ("ping", json!({})),
    ] {
        Mock::given(method("POST"))
            .and(path("/private/panel/api/mcp"))
            .and(query_param("toolsets", "panel,clients,inbounds,server"))
            .and(headers(
                "accept",
                vec!["application/json", "text/event-stream"],
            ))
            .and(wiremock::matchers::body_partial_json(
                json!({"method":request,"id":1}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "jsonrpc":"2.0","id":1,"result":result
            })))
            .expect(1)
            .mount(&server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/private/panel/api/mcp"))
        .and(body_json(
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        ))
        .respond_with(ResponseTemplate::new(202))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/mcp"))
        .and(|request: &wiremock::Request| request.url.query().is_none())
        .and(wiremock::matchers::body_partial_json(
            json!({"method":"tools/list"}),
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"jsonrpc":"1.0","id":2,"result":{"tools":[]}})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let client = client(&server);
    let api = client
        .mcp()
        .with_toolsets(&[Panel, Clients, Inbounds, Server]);
    assert!(matches!(api.initialize(&xui_rs::McpImplementation {
        name:"test".into(), version:"1".into(), title: None,
    }).await.unwrap(), McpResponse::Success { result } if result.server_info.name == "3x-ui"));
    api.initialized().await.unwrap();
    assert!(
        matches!(api.list_tools(None).await.unwrap(), McpResponse::Success { result } if result.tools.len() == 1)
    );
    let McpResponse::Success { result } = api
        .call_tool("get_server_status", &json!({}))
        .await
        .unwrap()
    else {
        panic!("expected tool response");
    };
    assert!(!format!("{result:?}").contains("secret-output"));
    assert!(matches!(
        api.ping().await.unwrap(),
        McpResponse::Success { result: () }
    ));
    assert_eq!(
        client.mcp().list_tools(None).await.unwrap_err().kind(),
        xui_rs::ErrorKind::Api
    );
}

#[tokio::test]
async fn client_group_hosts_and_history_match_runtime_fields() {
    let server = MockServer::start().await;
    let paths = [
        (
            "GET",
            "clients/usageHistory/alice",
            json!({
                "email":"alice","lifetimeUp":8,"lifetimeDown":13,"currentUp":0,"currentDown":0,
                "nodes":[], "changes":[], "windows":[{"id":1,"email":"alice","at":1,"up":8,"down":13,"reason":"reset"}]
            }),
        ),
        (
            "GET",
            "clients/get/subId/id",
            json!([
                {"client":{"email":"alice"},"usedTraffic":4,"tunnelAllowedIPs":{"7":"10.0.0.2/32,fd00::2/128","9":""}},
                {"client":{"email":"bob"},"usedTraffic":0,"tunnelAllowedIPs":null},
                {"client":{"email":"charlie"},"usedTraffic":0}
            ]),
        ),
        (
            "POST",
            "clients/renewalPreview",
            json!({
                "timeZone":"UTC","renewAt":"","validThrough":"","nextExpiry":"","suggestedExpiryTime":0,
                "suggestedExpiry":"","renewals":0,"canRenew":false,"delayedStart":false
            }),
        ),
        ("POST", "clients/groups/create", json!({"name":"team"})),
        ("POST", "clients/groups/rename", json!({"affected":1})),
        (
            "POST",
            "clients/bulkAdjust",
            json!({"adjusted":1,"externalLinks":{"added":1,"skipped":0,"errors":0}}),
        ),
        ("POST", "clients/hwids/alice/3/block", Value::Null),
    ];
    for (verb, suffix, data) in paths {
        let mock = Mock::given(method(verb)).and(path(format!("/private/panel/api/{suffix}")));
        let mock = match suffix {
            "clients/groups/create" => {
                mock.and(body_json(json!({"name":"team","hostGroupIds":["group-1"]})))
            }
            "clients/groups/rename" => mock.and(body_json(
                json!({"oldName":"team","newName":"team2","hostGroupIds":[]}),
            )),
            "clients/hwids/alice/3/block" => mock.and(body_json(json!({"blocked":false}))),
            "clients/bulkAdjust" => mock.and(body_json(json!({
                "emails":["alice"],"externalLinks":[{"kind":"subscription","value":"https://sub.example.test/test","remark":"","enable":false,"expiryTime":2_000_000_000_000_i64,"namePrefix":"edge-"}]
            }))),
            _ => mock,
        };
        mock.respond_with(response(data))
            .expect(1)
            .mount(&server)
            .await;
    }

    let client = client(&server);
    let api = client.clients();
    assert_eq!(
        api.usage_history("alice").await.unwrap().windows[0].reason,
        xui_rs::TrafficWindowReason::Reset
    );
    let details = api.get_by_subscription_id("id").await.unwrap();
    assert_eq!(details[0].used_traffic, 4);
    assert_eq!(
        details[0].tunnel_allowed_ips[&7],
        ["10.0.0.2/32", "fd00::2/128"]
    );
    assert!(details[0].tunnel_allowed_ips[&9].is_empty());
    assert!(details[1].tunnel_allowed_ips.is_empty());
    assert!(details[2].tunnel_allowed_ips.is_empty());
    let request = xui_rs::ClientRenewalPreviewRequest::default();
    assert!(!api.renewal_preview(&request).await.unwrap().can_renew);
    api.create_group_with_hosts("team", &["group-1"])
        .await
        .unwrap();
    api.rename_group_with_hosts("team", "team2", Some(&[]))
        .await
        .unwrap();
    let link = xui_rs::ClientExternalLinkInput {
        kind: xui_rs::ClientExternalLinkKind::Subscription,
        value: "https://sub.example.test/test".into(),
        remark: String::new(),
        enable: Some(false),
        expiry_time: Some(2_000_000_000_000),
        name_prefix: Some("edge-".into()),
    };
    assert_eq!(
        api.bulk_append_external_links(&["alice"], &[link])
            .await
            .unwrap()
            .external_links
            .unwrap()
            .added,
        1
    );
    api.set_hwid_blocked("alice", 3, false).await.unwrap();
}

#[tokio::test]
async fn group_host_bindings_send_literal_arrays_and_support_dot_only_names() {
    let server = MockServer::start().await;
    for ids in [vec!["group-1"], vec![]] {
        Mock::given(method("POST"))
            .and(path("/private/panel/api/clients/groups/team/hosts"))
            .and(body_json(json!({"hostGroupIds":ids})))
            .respond_with(response(json!({"hostGroupIds":ids})))
            .expect(1)
            .mount(&server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/private/panel/api/clients/groups/rename"))
        .and(body_json(
            json!({"oldName":"..","newName":"..","hostGroupIds":["group-2","group-1"]}),
        ))
        .respond_with(response(json!({"affected":1})))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let api = client.clients();
    assert_eq!(
        api.set_group_hosts("team", &["group-1"]).await.unwrap(),
        ["group-1"]
    );
    assert!(
        api.set_group_hosts("team", &[] as &[&str])
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        api.set_group_hosts("..", &[" group-2 ", "", "group-1", "group-2"])
            .await
            .unwrap(),
        ["group-2", "group-1"]
    );
}

#[tokio::test]
async fn new_node_and_server_operations_decode_controller_shapes() {
    let server = MockServer::start().await;
    let overview = json!({
        "cpu":[{"t":123,"v":15.2}],"mem":[],"swap":null,"diskUsage":null,
        "netUp":null,"netDown":null,"tcpCount":null,"udpCount":null
    });
    let paths = [
        ("GET", "nodes/list", json!([])),
        ("POST", "nodes/restartXray/4", Value::Null),
        ("POST", "nodes/restartPanel/4", Value::Null),
        ("GET", "server/overviewHistory/5", overview),
        (
            "GET",
            "server/networkInterfaces",
            json!({"automatic":"eth0","automaticError":"","interfaces":[{"name":"eth0","up":true}]}),
        ),
        (
            "GET",
            "inbounds/amneziawgKernelReadiness",
            json!({"ready":false,"blockers":[{"code":"module"}],"installCommand":"x-ui install-awg-kernel"}),
        ),
        (
            "GET",
            "hosts/raw",
            json!([{"id":7,"groupId":"group-1","inboundId":3,"snis":["a.example","b.example"]}]),
        ),
        ("POST", "setting/testWechat", Value::Null),
        (
            "POST",
            "setting/tgBotCapabilities",
            json!({"inlineEnabled":false,"groupPrivacy":true,"username":"bot","running":true}),
        ),
        (
            "POST",
            "xray/warp/regMasque",
            json!(
                r#"{"privateKey":"secret","publicKey":"public","address":["10.0.0.2"],"endpoint":"warp.example"}"#
            ),
        ),
    ];
    for (verb, route, data) in paths {
        Mock::given(method(verb))
            .and(path(format!("/private/panel/api/{route}")))
            .respond_with(response(data))
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = client(&server);
    assert!(client.nodes().list().await.unwrap().is_empty());
    client.nodes().restart_xray(4).await.unwrap();
    client.nodes().restart_panel(4).await.unwrap();
    assert_eq!(
        client
            .server()
            .network_interfaces()
            .await
            .unwrap()
            .automatic,
        "eth0"
    );
    assert_eq!(
        client
            .server()
            .overview_history(xui_rs::HistoryBucket::Minutes5)
            .await
            .unwrap()
            .cpu
            .len(),
        1
    );
    assert_eq!(
        client
            .inbounds()
            .amneziawg_kernel_readiness()
            .await
            .unwrap()
            .blockers[0]
            .code,
        xui_rs::AmneziaWgKernelBlockerCode::Module
    );
    assert_eq!(client.hosts().raw().await.unwrap()[0].options.snis.len(), 2);
    client.settings().test_wechat().await.unwrap();
    assert!(
        client
            .settings()
            .telegram_bot_capabilities()
            .await
            .unwrap()
            .running
    );
    let warp = client.xray_settings().register_warp_masque().await.unwrap();
    assert_eq!(warp.private_key, "secret");
    assert!(!format!("{warp:?}").contains("secret"));
}

#[tokio::test]
async fn node_traffic_topology_is_omitted_at_the_same_revision() {
    let server = MockServer::start().await;
    for (revision, structure) in [
        (None, json!({"inbounds":null,"attachments":[]})),
        (Some("rev1"), Value::Null),
    ] {
        let mock =
            Mock::given(method("GET")).and(path("/private/panel/api/inbounds/trafficSnapshot"));
        let mock = if let Some(revision) = revision {
            mock.and(query_param("revision", revision))
        } else {
            mock.and(|request: &Request| request.url.query().is_none())
        };
        mock.respond_with(response(json!({
            "version":1,"revision":"rev1","structure":structure,"inboundTraffic":null,
            "clients":[],"onlineEmails":null,"onlineTree":null,"activeInboundTree":{},"lastOnlineMap":{}
        })))
        .expect(1)
        .mount(&server)
        .await;
    }

    let client = client(&server);
    let api = client.inbounds();
    let initial = api.traffic_snapshot(None).await.unwrap();
    assert!(initial.structure.is_some());
    let subsequent = api.traffic_snapshot(Some(&initial.revision)).await.unwrap();
    assert_eq!(subsequent.revision, initial.revision);
    assert!(subsequent.structure.is_none());
}

#[tokio::test]
async fn form_probes_preserve_private_target_diagnostics() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/server/getRemoteCertHash"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success":false,"msg":"private target","obj":{"privateTarget":true}
        })))
        .expect(1)
        .mount(&server)
        .await;
    let error = client(&server)
        .server()
        .remote_certificate_hashes("127.0.0.1")
        .await
        .unwrap_err();
    assert_eq!(error.kind(), xui_rs::ErrorKind::PrivateTarget);
    assert_eq!(error.method(), Some(&reqwest::Method::POST));
    assert!(error.url().unwrap().path().ends_with("/getRemoteCertHash"));
    assert!(error.status().is_none());
}

#[test]
fn node_identity_configuration_rejects_plaintext_and_invalid_pem() {
    let bad_pem = b"invalid key bytes";
    let plaintext = Client::builder("http://node.example/")
        .unwrap()
        .node_tls_identity(bad_pem, None)
        .unwrap_err();
    assert!(
        matches!(plaintext, xui_rs::Error::Configuration(message) if message.contains("HTTPS"))
    );
    let invalid = Client::builder("https://node.example/")
        .unwrap()
        .node_tls_identity(bad_pem, None)
        .unwrap_err();
    assert!(
        matches!(invalid, xui_rs::Error::Configuration(message) if message.contains("invalid node TLS identity"))
    );
}

#[test]
fn keep_alive_supports_canonical_range_zero_and_api_null() {
    let value: xui_rs::KeepAlive = serde_json::from_value(json!("4-12")).unwrap();
    let xui_rs::KeepAlive::Range(range) = value else {
        panic!("expected range");
    };
    assert_eq!((range.min(), range.max()), (4, 12));
    assert_eq!(serde_json::to_value(value).unwrap(), "4-12");
    assert_eq!(
        serde_json::from_value::<xui_rs::KeepAlive>(Value::Null).unwrap(),
        xui_rs::KeepAlive::Seconds(0)
    );
    assert_eq!(
        serde_json::from_value::<xui_rs::KeepAlive>(json!("0")).unwrap(),
        xui_rs::KeepAlive::Seconds(0)
    );
    for malformed in ["9-1", "01-2", "1-65536"] {
        assert!(serde_json::from_value::<xui_rs::KeepAlive>(json!(malformed)).is_err());
    }
    assert_eq!(
        serde_json::from_value::<xui_rs::KeepAlive>(json!(25)).unwrap(),
        xui_rs::KeepAlive::Seconds(25)
    );
    let record: xui_rs::ClientRecord = serde_json::from_value(json!({"keepAlive":70000})).unwrap();
    assert_eq!(record.keep_alive, xui_rs::KeepAlive::LegacySeconds(70_000));
    assert_eq!(serde_json::to_value(&record).unwrap()["keepAlive"], 70_000);
    assert!(
        serde_json::to_value(record.to_config())
            .unwrap()
            .get("keepAlive")
            .is_none()
    );
}

#[tokio::test]
async fn client_export_keeps_legacy_intervals_but_mutation_methods_reject_them() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/private/panel/api/clients/export"))
        .respond_with(response(json!([
            {"client":{"email":"legacy","keepAlive":70000},"inboundIds":[7]}
        ])))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let api = client.clients();
    let export = api.export().await.unwrap();
    assert_eq!(
        serde_json::to_value(&export).unwrap()[0]["client"]["keepAlive"],
        70_000
    );

    let request = &export[0];
    let patch = ClientPatch {
        keep_alive: request.client.keep_alive,
        ..Default::default()
    };
    for error in [
        api.create(request).await.unwrap_err(),
        api.update("legacy", &request.client).await.unwrap_err(),
        api.patch("legacy", &patch).await.unwrap_err(),
        api.bulk_create(&export).await.unwrap_err(),
        api.import(&export).await.unwrap_err(),
    ] {
        assert_eq!(error.kind(), xui_rs::ErrorKind::Configuration);
        assert!(
            error
                .to_string()
                .contains("legacy keepalive interval 70000")
        );
    }
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
}

#[tokio::test]
async fn client_link_replacement_keeps_controls_from_the_read_response() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/private/panel/api/clients/get/alice"))
        .respond_with(response(json!({
            "client":{"email":"alice"}, "usedTraffic":0,
            "externalLinks":[
                {"id":7,"kind":"subscription","value":"https://example.test/disabled",
                 "remark":"edge","enable":false,"expiryTime":2_000_000_000_000_i64,"namePrefix":"edge-"},
                {"id":8,"kind":"subscription","value":"https://example.test/default",
                 "enable":null}
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/private/panel/api/clients/alice/externalLinks"))
        .and(body_json(json!({"externalLinks":[
            {"kind":"subscription","value":"https://example.test/disabled",
             "remark":"edge","enable":false,"expiryTime":2_000_000_000_000_i64,"namePrefix":"edge-"},
            {"kind":"subscription","value":"https://example.test/default",
             "remark":"","expiryTime":0,"namePrefix":""}
        ]})))
        .respond_with(response(Value::Null))
        .expect(1)
        .mount(&server)
        .await;
    let client = client(&server);
    let api = client.clients();
    let details = api.get("alice").await.unwrap();
    let row = &details.external_links[0];
    assert_eq!(row.enable, Some(false));
    assert_eq!(row.expiry_time, 2_000_000_000_000);
    assert_eq!(row.name_prefix, "edge-");
    let input = details
        .external_links
        .iter()
        .map(xui_rs::ClientExternalLink::to_input)
        .collect::<Vec<_>>();
    api.set_external_links("alice", &input).await.unwrap();
}

#[test]
fn forwarding_round_trip_omits_empty_values_unless_explicitly_cleared() {
    let empty: xui_rs::ClientRecord = serde_json::from_value(json!({"forwardedPorts":""})).unwrap();
    let mut config = empty.to_config();
    assert!(
        serde_json::to_value(&config)
            .unwrap()
            .get("forwardedPorts")
            .is_none()
    );
    config.forwarded_ports = Some(String::new());
    assert_eq!(serde_json::to_value(&config).unwrap()["forwardedPorts"], "");
    let configured: xui_rs::ClientRecord =
        serde_json::from_value(json!({"forwardedPorts":"8022"})).unwrap();
    assert_eq!(
        serde_json::to_value(configured.to_config()).unwrap()["forwardedPorts"],
        "8022"
    );
}
