//! Explicit HTTP routing must work independently of the WebSocket stack.

#![cfg(feature = "proxy")]

use wiremock::{Mock, MockServer, ResponseTemplate, matchers};
use xui_rs::{Client, ErrorKind, ProxyConfig, SubscriptionClient};

#[tokio::test]
async fn panel_and_subscription_http_use_the_explicit_proxy() {
    let proxy = MockServer::start().await;
    Mock::given(matchers::method("GET"))
        .and(matchers::header("host", "panel.invalid"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(r#"{"success":true,"obj":{"cpu":12.5}}"#, "application/json"),
        )
        .expect(1)
        .mount(&proxy)
        .await;
    Mock::given(matchers::method("GET"))
        .and(matchers::header("host", "subscription.invalid"))
        .respond_with(ResponseTemplate::new(200).set_body_string("dmxlc3M6Ly9wcm94aWVk"))
        .expect(1)
        .mount(&proxy)
        .await;
    let route = ProxyConfig::new(proxy.uri()).unwrap();
    let panel = Client::builder("http://panel.invalid/nested/")
        .unwrap()
        .bearer_token("fixture")
        .proxy(route.clone())
        .build()
        .unwrap();
    let subscriptions = SubscriptionClient::builder("http://subscription.invalid/")
        .unwrap()
        .proxy(route)
        .build()
        .unwrap();
    let status = panel.server().status().await.unwrap();
    assert!((status.cpu - 12.5).abs() < 0.001);
    let response = subscriptions.raw("fixture").await.unwrap();
    assert_eq!(response.content.as_str(), "dmxlc3M6Ly9wcm94aWVk");
}

#[test]
fn https_proxy_cannot_request_a_node_identity() {
    let error = Client::builder("https://panel.invalid/")
        .unwrap()
        .node_tls_identity(include_bytes!("fixtures/websocket-test-identity.pem"), None)
        .unwrap()
        .proxy_url("https://proxy.invalid/")
        .unwrap()
        .build()
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Configuration);
}
