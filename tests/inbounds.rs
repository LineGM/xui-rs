#![allow(missing_docs)]

use reqwest::Method;
use serde_json::{Value, json};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers};
use xui_rs::{
    Client, ClientTrafficUsage, Error, FallbackInput, InboundConfig, InboundProtocol,
    TrafficPushRequest,
};

fn inbound_json(id: i64) -> Value {
    json!({
        "id": id,
        "up": 10,
        "down": 20,
        "total": 0,
        "remark": "primary",
        "subSortIndex": 1,
        "enable": true,
        "expiryTime": 0,
        "trafficReset": "never",
        "trafficResetDay": 1,
        "lastTrafficResetTime": 0,
        "clientStats": [],
        "listen": "",
        "port": 443,
        "protocol": "vless",
        "settings": {"clients": []},
        "streamSettings": {"network": "tcp"},
        "tag": "in-443-tcp",
        "sniffing": {"enabled": true},
        "shareAddrStrategy": "node",
        "shareAddr": ""
    })
}

async fn mount_endpoint(server: &MockServer, method: Method, path: &str, object: Option<Value>) {
    let mut body = json!({"success": true, "msg": "success"});
    if let Some(object) = object {
        body["obj"] = object;
    }
    Mock::given(matchers::method(method.as_str()))
        .and(matchers::path(path))
        .and(matchers::header("authorization", "Bearer api-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn empty_all_links_normalizes_the_upstream_null_slice() {
    let server = MockServer::start().await;
    Mock::given(matchers::method("GET"))
        .and(matchers::path("/panel/api/inbounds/allLinks"))
        .and(matchers::header("authorization", "Bearer api-secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "msg": "success",
            "obj": null
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder(server.uri())
        .unwrap()
        .bearer_token("api-secret")
        .build()
        .unwrap();
    assert!(client.inbounds().all_links().await.unwrap().is_empty());
}

/// Exercises inbound routes against HTTP mocks to verify methods, authentication, and payloads.
#[tokio::test]
#[allow(clippy::too_many_lines)]
async fn inbound_lifecycle_and_administration_use_expected_wire_formats() {
    let server = MockServer::start().await;
    let routes = [
        (
            Method::GET,
            "/panel/api/inbounds/list",
            Some(json!([inbound_json(7)])),
        ),
        (
            Method::GET,
            "/panel/api/inbounds/list/slim",
            Some(json!([inbound_json(7)])),
        ),
        (
            Method::GET,
            "/panel/api/inbounds/options",
            Some(json!([{
                "id": 7,
                "remark": "primary",
                "tag": "in-443-tcp",
                "protocol": "vless",
                "port": 443,
                "enable": true,
                "tlsFlowCapable": true,
                "ssMethod": ""
            }])),
        ),
        (
            Method::GET,
            "/panel/api/inbounds/allLinks",
            Some(json!(["vless://link"])),
        ),
        (
            Method::GET,
            "/panel/api/inbounds/get/7",
            Some(inbound_json(7)),
        ),
        (
            Method::GET,
            "/panel/api/inbounds/7/fallbacks",
            Some(json!([{
                "id": 1,
                "masterId": 7,
                "childId": 8,
                "name": "",
                "alpn": "h2",
                "path": "/fallback",
                "dest": "",
                "xver": 2,
                "sortOrder": 0
            }])),
        ),
        (
            Method::POST,
            "/panel/api/inbounds/add",
            Some(inbound_json(7)),
        ),
        (Method::POST, "/panel/api/inbounds/del/7", Some(json!(7))),
        (
            Method::POST,
            "/panel/api/inbounds/bulkDel",
            Some(json!({"deleted": 1, "skipped": []})),
        ),
        (
            Method::POST,
            "/panel/api/inbounds/update/7",
            Some(inbound_json(7)),
        ),
        (Method::POST, "/panel/api/inbounds/setEnable/7", None),
        (Method::POST, "/panel/api/inbounds/7/subSortIndex", None),
        (Method::POST, "/panel/api/inbounds/7/resetTraffic", None),
        (
            Method::POST,
            "/panel/api/inbounds/7/delAllClients",
            Some(json!({"deleted": 2, "skipped": []})),
        ),
        (Method::POST, "/panel/api/inbounds/resetAllTraffics", None),
        (
            Method::POST,
            "/panel/api/inbounds/import",
            Some(inbound_json(8)),
        ),
        (Method::POST, "/panel/api/inbounds/7/fallbacks", None),
        (Method::POST, "/panel/api/inbounds/pushClientTraffics", None),
    ];
    for (method, path, object) in routes {
        mount_endpoint(&server, method, path, object).await;
    }

    let client = Client::builder(server.uri())
        .unwrap()
        .bearer_token("api-secret")
        .build()
        .unwrap();
    let mut config = InboundConfig::new(InboundProtocol::Vless, 443);
    config.remark = "primary".to_owned();
    config.settings = json!({"clients": []});

    assert_eq!(client.inbounds().list().await.unwrap()[0].id, 7);
    assert_eq!(client.inbounds().list_slim().await.unwrap()[0].id, 7);
    assert!(client.inbounds().options().await.unwrap()[0].tls_flow_capable);
    assert_eq!(
        client.inbounds().all_links().await.unwrap(),
        ["vless://link"]
    );
    assert_eq!(client.inbounds().get(7).await.unwrap().id, 7);
    assert_eq!(client.inbounds().fallbacks(7).await.unwrap()[0].child_id, 8);
    assert_eq!(client.inbounds().create(&config).await.unwrap().id, 7);
    assert_eq!(client.inbounds().delete(7).await.unwrap(), 7);
    assert_eq!(
        client.inbounds().delete_many(&[7]).await.unwrap().deleted,
        1
    );
    assert_eq!(client.inbounds().update(7, &config).await.unwrap().id, 7);
    client.inbounds().set_enabled(7, false).await.unwrap();
    client
        .inbounds()
        .set_subscription_sort_index(7, 2)
        .await
        .unwrap();
    client.inbounds().reset_traffic(7).await.unwrap();
    assert_eq!(
        client
            .inbounds()
            .delete_all_clients(7)
            .await
            .unwrap()
            .deleted,
        2
    );
    client.inbounds().reset_all_traffic().await.unwrap();
    assert_eq!(client.inbounds().import(&config).await.unwrap().id, 8);
    client
        .inbounds()
        .set_fallbacks(
            7,
            &[FallbackInput {
                child_id: 8,
                path: "/fallback".to_owned(),
                xver: 2,
                ..FallbackInput::default()
            }],
        )
        .await
        .unwrap();
    client
        .inbounds()
        .push_client_traffic(&TrafficPushRequest::new(
            "master-guid",
            vec![ClientTrafficUsage {
                email: "client@example.com".to_owned(),
                up: 10,
                down: 20,
            }],
        ))
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();
    let import = requests
        .iter()
        .find(|request| request.url.path() == "/panel/api/inbounds/import")
        .unwrap();
    assert_eq!(
        import.headers["content-type"].to_str().unwrap(),
        "application/x-www-form-urlencoded"
    );
    assert!(String::from_utf8_lossy(&import.body).starts_with("data=%7B"));
}

#[tokio::test]
async fn mutating_inbound_requests_send_expected_wire_payloads() {
    let server = MockServer::start().await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/panel/api/inbounds/setEnable/9"))
        .and(matchers::body_json(json!({"enable": false})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"success": true})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/panel/api/inbounds/bulkDel"))
        .and(matchers::body_json(json!({"ids": [9, 10]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": true,
            "obj": {"deleted": 2}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/panel/api/inbounds/pushClientTraffics"))
        .and(matchers::body_json(json!({
            "masterGuid": "master-guid",
            "traffics": [{"email": "alice", "up": 100, "down": 200}]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"success": true})))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::builder(server.uri())
        .unwrap()
        .bearer_token("api-secret")
        .build()
        .unwrap();
    client.inbounds().set_enabled(9, false).await.unwrap();
    assert_eq!(
        client
            .inbounds()
            .delete_many(&[9, 10])
            .await
            .unwrap()
            .deleted,
        2
    );
    client
        .inbounds()
        .push_client_traffic(&TrafficPushRequest::new(
            "master-guid",
            vec![ClientTrafficUsage {
                email: "alice".to_owned(),
                up: 100,
                down: 200,
            }],
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn inbound_api_failures_keep_operation_context() {
    let server = MockServer::start().await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/panel/api/inbounds/del/42"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "success": false,
            "msg": "inbound is attached to a node"
        })))
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::builder(server.uri())
        .unwrap()
        .bearer_token("api-secret")
        .build()
        .unwrap();

    let error = client.inbounds().delete(42).await.unwrap_err();

    assert!(matches!(
        error,
        Error::Api { method, url, message }
            if method == Method::POST
                && url.path() == "/panel/api/inbounds/del/42"
                && message == "inbound is attached to a node"
    ));
}

#[test]
fn typed_transport_edits_preserve_open_json_and_explicit_empty_values() {
    use xui_rs::{SniffingDestination, SniffingSettings, TcpSettings, WebSocketSettings};

    let mut config = InboundConfig::new(InboundProtocol::Vless, 443);
    config.settings = json!({"clients": [], "extension": [42]});
    config.stream_settings = json!({
        "security":"tls", "tlsSettings":{"future":true},
        "wsSettings":{"headers":{"X-Key":"private"}, "host":"old"},
        "tcpSettings":{"header":{"type":"none"}}
    });
    config.sniffing = json!({"routeOnly":true, "future":{}, "domainsExcluded":["private"]});
    config
        .set_tcp(TcpSettings::new().with_accept_proxy_protocol(false))
        .unwrap();
    assert_eq!(config.stream_settings["network"], "tcp");
    config
        .set_websocket(
            &WebSocketSettings::new()
                .with_path("/private")
                .with_heartbeat_period(0),
        )
        .unwrap();
    config
        .set_sniffing(
            &SniffingSettings::new()
                .with_enabled(false)
                .with_dest_override(vec![
                    SniffingDestination::Http,
                    SniffingDestination::Tls,
                    SniffingDestination::Quic,
                    SniffingDestination::FakeDns,
                ]),
        )
        .unwrap();

    let value = serde_json::to_value(&config).unwrap();
    assert_eq!(value["settings"], json!({"clients": [], "extension": [42]}));
    assert_eq!(
        value["streamSettings"],
        json!({
            "network":"ws", "security":"tls", "tlsSettings":{"future":true},
            "wsSettings":{"headers":{"X-Key":"private"}, "host":"old",
                          "path":"/private", "heartbeatPeriod":0},
            "tcpSettings":{"header":{"type":"none"}, "acceptProxyProtocol":false}
        })
    );
    assert_eq!(
        value["sniffing"],
        json!({
            "enabled":false, "destOverride":["http","tls","quic","fakedns"],
            "routeOnly":true, "future":{}, "domainsExcluded":["private"]
        })
    );
    let mut decoded: InboundConfig = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, config);
    assert!(!format!("{decoded:?}").contains("private"));
    decoded
        .set_websocket(&WebSocketSettings::new().with_host(""))
        .unwrap();
    decoded
        .set_sniffing(&SniffingSettings::new().with_dest_override(vec![]))
        .unwrap();
    assert_eq!(decoded.stream_settings["wsSettings"]["host"], "");
    assert_eq!(decoded.stream_settings["wsSettings"]["path"], "/private");
    assert_eq!(decoded.sniffing["destOverride"], json!([]));
    assert_eq!(decoded.sniffing["future"], json!({}));
}

#[test]
fn transport_edits_create_objects_and_reject_malformed_fragments_without_data_loss() {
    use xui_rs::{SniffingSettings, TcpSettings, WebSocketSettings};

    let mut config = InboundConfig::new(InboundProtocol::Vless, 443);
    config.set_tcp(TcpSettings::default()).unwrap();
    assert_eq!(
        config.stream_settings,
        json!({"network":"tcp", "tcpSettings":{}})
    );
    for malformed in [json!(null), json!("private"), json!([])] {
        config.stream_settings = malformed.clone();
        config.sniffing = malformed.clone();
        let before = config.clone();
        assert!(config.set_tcp(TcpSettings::default()).is_err());
        assert!(config.set_sniffing(&SniffingSettings::default()).is_err());
        assert_eq!(config, before);

        config.stream_settings = json!({"network":"tcp", "wsSettings":malformed});
        let before = config.clone();
        let error = config
            .set_websocket(&WebSocketSettings::default())
            .unwrap_err();
        assert_eq!(error.kind(), xui_rs::ErrorKind::Configuration);
        assert!(!error.to_string().contains("private"));
        assert_eq!(config, before);
    }
}

#[test]
fn xray_builders_distinguish_omission_and_redact_private_values() {
    use xui_rs::{SniffingSettings, TcpSettings, WebSocketSettings};

    assert_eq!(json!(TcpSettings::new()), json!({}));
    assert_eq!(json!(WebSocketSettings::new()), json!({}));
    assert_eq!(json!(SniffingSettings::new()), json!({}));
    let websocket = WebSocketSettings::new()
        .with_path("/private")
        .with_host("private.example")
        .with_accept_proxy_protocol(false);
    assert!(!format!("{websocket:?}").contains("private"));
    assert_eq!(
        json!(websocket),
        json!({"path":"/private","host":"private.example","acceptProxyProtocol":false})
    );
    let sniffing = SniffingSettings::new()
        .with_metadata_only(false)
        .with_route_only(false);
    assert_eq!(
        json!(sniffing),
        json!({"metadataOnly":false,"routeOnly":false})
    );
}
