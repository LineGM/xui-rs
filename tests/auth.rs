#![allow(missing_docs)]

use wiremock::{Mock, MockServer, ResponseTemplate, matchers};
use xui_rs::{Client, Error, LoginRequest};

fn json_response(body: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

async fn mount_csrf(server: &MockServer, expected_calls: u64) {
    Mock::given(matchers::method("GET"))
        .and(matchers::path("/secret/csrf-token"))
        .respond_with(
            json_response(serde_json::json!({
                "success": true,
                "obj": "csrf-value"
            }))
            .insert_header(
                "set-cookie",
                "3x-ui=preauth-cookie; Path=/secret/; HttpOnly; SameSite=Lax",
            ),
        )
        .expect(expected_calls)
        .mount(server)
        .await;
}

#[tokio::test]
async fn login_fetches_csrf_and_lets_cookie_jar_manage_the_session() {
    let server = MockServer::start().await;
    Mock::given(matchers::method("GET"))
        .and(matchers::path("/secret/csrf-token"))
        .and(|request: &wiremock::Request| !request.headers.contains_key("cookie"))
        .respond_with(
            json_response(serde_json::json!({"success": true, "obj": "csrf-value"}))
                .insert_header("set-cookie", "3x-ui=preauth-cookie; Path=/secret/"),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(matchers::method("GET"))
        .and(matchers::path("/secret/csrf-token"))
        .and(matchers::header("cookie", "3x-ui=authenticated-cookie"))
        .respond_with(json_response(
            serde_json::json!({"success": true, "obj": "session-csrf"}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/secret/login"))
        .and(matchers::header("x-csrf-token", "csrf-value"))
        .and(matchers::header("cookie", "3x-ui=preauth-cookie"))
        .and(matchers::body_json(serde_json::json!({
            "username": "admin",
            "password": "password",
            "twoFactorCode": "123456"
        })))
        .respond_with(
            json_response(serde_json::json!({
                "success": true,
                "msg": "Logged in successfully"
            }))
            .insert_header(
                "set-cookie",
                "3x-ui=authenticated-cookie; Path=/secret/; HttpOnly; SameSite=Lax",
            ),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/secret/logout"))
        .and(matchers::header("x-csrf-token", "session-csrf"))
        .and(matchers::header("cookie", "3x-ui=authenticated-cookie"))
        .respond_with(json_response(serde_json::json!({ "success": true })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::new(format!("{}/secret", server.uri())).unwrap();
    client
        .auth()
        .login(LoginRequest::new("admin", "password").with_two_factor_code("123456"))
        .await
        .unwrap();
    client.auth().logout().await.unwrap();
}

#[tokio::test]
async fn csrf_initialization_is_shared_between_concurrent_clones() {
    let server = MockServer::start().await;
    mount_csrf(&server, 1).await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/secret/getTwoFactorEnable"))
        .and(matchers::header("x-csrf-token", "csrf-value"))
        .and(matchers::header("cookie", "3x-ui=preauth-cookie"))
        .respond_with(json_response(serde_json::json!({
            "success": true,
            "obj": false
        })))
        .expect(2)
        .mount(&server)
        .await;

    let client = Client::new(format!("{}/secret/", server.uri())).unwrap();
    let clone = client.clone();
    let (first, second) = tokio::join!(
        client.auth().is_two_factor_enabled(),
        clone.auth().is_two_factor_enabled()
    );

    assert!(!first.unwrap());
    assert!(!second.unwrap());
}

#[tokio::test]
async fn panel_level_failure_is_a_typed_error() {
    let server = MockServer::start().await;
    mount_csrf(&server, 1).await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/secret/login"))
        .respond_with(json_response(serde_json::json!({
            "success": false,
            "msg": "Wrong username or password"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let client = Client::new(format!("{}/secret", server.uri())).unwrap();
    let error = client
        .auth()
        .login(LoginRequest::new("admin", "wrong"))
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        Error::Api { message, .. } if message == "Wrong username or password"
    ));
}

#[tokio::test]
async fn csrf_tokens_are_redacted_in_debug_output() {
    let server = MockServer::start().await;
    mount_csrf(&server, 1).await;
    let client = Client::new(format!("{}/secret", server.uri())).unwrap();

    let token = client.auth().csrf_token().await.unwrap();

    assert_eq!(token.expose(), "csrf-value");
    assert!(!format!("{token:?}").contains("csrf-value"));
}

#[tokio::test]
async fn forbidden_session_request_refreshes_csrf_and_retries_once() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    let server = MockServer::start().await;
    mount_csrf(&server, 2).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let responder_calls = Arc::clone(&calls);
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/secret/getTwoFactorEnable"))
        .and(matchers::header("x-csrf-token", "csrf-value"))
        .respond_with(move |_: &wiremock::Request| {
            if responder_calls.fetch_add(1, Ordering::SeqCst) == 0 {
                ResponseTemplate::new(403)
            } else {
                json_response(serde_json::json!({ "success": true, "obj": true }))
            }
        })
        .expect(2)
        .mount(&server)
        .await;

    let client = Client::new(format!("{}/secret", server.uri())).unwrap();

    assert!(client.auth().is_two_factor_enabled().await.unwrap());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

const ADJUST: &str = "/secret/panel/api/clients/bulkAdjust";

async fn adjust(client: &Client) -> xui_rs::Result<xui_rs::BulkAdjustResult> {
    client
        .clients()
        .bulk_adjust(&xui_rs::BulkAdjustRequest {
            emails: vec!["sample".into()],
            add_days: 30,
            ..Default::default()
        })
        .await
}

#[tokio::test]
async fn session_write_replays_only_with_a_fresh_token_and_stops_at_two_attempts() {
    for second_status in [200, 403, 503] {
        let server = MockServer::start().await;
        for (token, priority) in [("initial", 1), ("fresh", 2)] {
            let response = if priority == 2 && second_status == 503 {
                ResponseTemplate::new(503)
            } else {
                json_response(serde_json::json!({"success": true, "obj": token}))
            };
            Mock::given(matchers::method("GET"))
                .and(matchers::path("/secret/csrf-token"))
                .respond_with(response)
                .with_priority(priority)
                .up_to_n_times(1)
                .expect(1)
                .mount(&server)
                .await;
        }
        Mock::given(matchers::method("POST"))
            .and(matchers::path(ADJUST))
            .and(matchers::header("x-csrf-token", "initial"))
            .respond_with(ResponseTemplate::new(403))
            .expect(1)
            .mount(&server)
            .await;
        let replay = second_status != 503;
        Mock::given(matchers::method("POST"))
            .and(matchers::path(ADJUST))
            .and(matchers::header("x-csrf-token", "fresh"))
            .respond_with(
                ResponseTemplate::new(second_status).set_body_json(serde_json::json!({
                    "success": true, "obj": {"adjusted": 1}
                })),
            )
            .expect(u64::from(replay))
            .mount(&server)
            .await;

        let client = Client::new(format!("{}/secret", server.uri())).unwrap();
        let result = adjust(&client).await;
        match second_status {
            200 => assert_eq!(result.unwrap().adjusted, 1),
            403 => assert!(result.unwrap_err().is_forbidden()),
            _ => assert!(result.unwrap_err().is_server_error()),
        }
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 3 + usize::from(replay));
        if replay {
            assert_eq!(requests[1].body, requests[3].body);
        }
    }
}

#[tokio::test]
async fn bearer_forbidden_does_not_fetch_csrf_or_repeat_a_write() {
    let server = MockServer::start().await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path(ADJUST))
        .and(matchers::header("authorization", "Bearer fixture"))
        .respond_with(ResponseTemplate::new(403))
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::builder(format!("{}/secret", server.uri()))
        .unwrap()
        .bearer_token("fixture")
        .build()
        .unwrap();
    assert!(adjust(&client).await.unwrap_err().is_forbidden());
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].headers.contains_key("x-csrf-token"));
}

#[tokio::test]
async fn other_session_write_errors_do_not_refresh_or_repeat() {
    use std::time::Duration;

    use xui_rs::ErrorKind;

    let rejected = json_response(serde_json::json!({"success":false,"msg":"403"}));
    let invalid = ResponseTemplate::new(200).set_body_string("{");
    let large = ResponseTemplate::new(200).set_body_bytes(vec![0; 257]);
    let delayed = ResponseTemplate::new(200).set_delay(Duration::from_secs(3));
    for (response, kind) in [
        (ResponseTemplate::new(401), ErrorKind::Unauthorized),
        (ResponseTemplate::new(429), ErrorKind::HttpStatus),
        (ResponseTemplate::new(500), ErrorKind::HttpStatus),
        (invalid, ErrorKind::Decode),
        (large, ErrorKind::ResponseTooLarge),
        (rejected, ErrorKind::Api),
        (delayed, ErrorKind::Transport),
    ] {
        let server = MockServer::start().await;
        mount_csrf(&server, 1).await;
        Mock::given(matchers::method("POST"))
            .and(matchers::path(ADJUST))
            .and(matchers::header("x-csrf-token", "csrf-value"))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        let client = Client::builder(format!("{}/secret", server.uri()))
            .unwrap()
            .response_body_limit(256)
            .timeout(Duration::from_secs(1))
            .build()
            .unwrap();
        let error = adjust(&client).await.unwrap_err();
        assert_eq!(error.kind(), kind);
        assert_eq!(error.is_timeout(), kind == ErrorKind::Transport);
        assert_eq!(server.received_requests().await.unwrap().len(), 2);
    }
}

#[tokio::test]
async fn connection_loss_after_a_write_does_not_trigger_replay() {
    let server = MockServer::start().await;
    mount_csrf(&server, 1).await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path(ADJUST))
        .and(matchers::header("x-csrf-token", "csrf-value"))
        .respond_with_err(|_: &wiremock::Request| {
            std::io::Error::from(std::io::ErrorKind::ConnectionReset)
        })
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::new(format!("{}/secret", server.uri())).unwrap();
    let error = adjust(&client).await.unwrap_err();
    assert_eq!(error.kind(), xui_rs::ErrorKind::Transport);
    assert!(!error.is_timeout());
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
}
