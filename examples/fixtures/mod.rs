//! Loopback fixtures for the recipe tests.

use serde_json::{Value, json};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers};
use xui_rs::Client;

pub fn panel(server: &MockServer) -> Client {
    Client::builder(format!("{}/nested/path/", server.uri()))
        .unwrap()
        .bearer_token("fixture")
        .timeout(std::time::Duration::from_secs(1))
        .build()
        .unwrap()
}

pub fn endpoint(method: &str, suffix: &str) -> wiremock::MockBuilder {
    Mock::given(matchers::method(method))
        .and(matchers::path(format!("/nested/path/panel/api/{suffix}")))
        .and(matchers::header("authorization", "Bearer fixture"))
}

pub fn success(value: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"success": true, "obj": value}))
}
