use std::collections::BTreeSet;

use serde_json::Value;

const SDK_ROUTES: &[(&str, &str, Option<&str>)] = &[
    ("get", "/panel/api/mcp", Some("get_panel_api_mcp")),
    (
        "get",
        "/panel/api/openapi.json",
        Some("get_panel_api_openapi_json"),
    ),
    (
        "post",
        "/panel/api/backuptotgbot",
        Some("post_panel_api_backuptotgbot"),
    ),
    ("get", "/{subPath}{subid}", Some("get_subPath_subid")),
    ("head", "/{subPath}{subid}", Some("head_subPath_subid")),
    ("get", "/{jsonPath}{subid}", Some("get_jsonPath_subid")),
    ("head", "/{jsonPath}{subid}", Some("head_jsonPath_subid")),
    ("get", "/{clashPath}{subid}", Some("get_clashPath_subid")),
    ("head", "/{clashPath}{subid}", Some("head_clashPath_subid")),
    (
        "get",
        "/{subPath}{subid}/hwid-status",
        Some("get_subPath_subid_hwid_status"),
    ),
    (
        "head",
        "/{subPath}{subid}/hwid-status",
        Some("head_subPath_subid_hwid_status"),
    ),
    ("get", "/mihomo/{subid}", None),
    ("head", "/mihomo/{subid}", None),
    ("get", "/clash-legacy/{subid}", None),
    ("head", "/clash-legacy/{subid}", None),
    ("get", "/csrf-token", Some("get_csrf_token")),
    (
        "get",
        "/panel/api/realityWatch/list",
        Some("get_panel_api_realityWatch_list"),
    ),
    (
        "get",
        "/panel/api/realityWatch/status/{id}",
        Some("get_panel_api_realityWatch_status_id"),
    ),
    ("get", "/sponsors", Some("get_sponsors")),
    (
        "post",
        "/getTwoFactorEnable",
        Some("post_getTwoFactorEnable"),
    ),
    ("post", "/login", Some("post_login")),
    ("post", "/logout", Some("post_logout")),
    ("post", "/panel/api/mcp", Some("post_panel_api_mcp")),
    (
        "post",
        "/panel/api/realityWatch/save/{id}",
        Some("post_panel_api_realityWatch_save_id"),
    ),
    (
        "post",
        "/panel/api/realityWatch/switch/{id}",
        Some("post_panel_api_realityWatch_switch_id"),
    ),
    (
        "post",
        "/panel/api/realityWatch/test",
        Some("post_panel_api_realityWatch_test"),
    ),
    ("get", "/sponsors/logo/{name}", None),
];

/// Checks API-document, backup, and subscription routes against both upstream contract snapshots.
#[test]
fn sdk_covers_every_remaining_openapi_and_source_http_route() {
    let openapi: Value =
        serde_json::from_str(include_str!("../spec/3x-ui-v3.13.0.openapi.json")).unwrap();
    let documented = openapi["paths"]
        .as_object()
        .unwrap()
        .iter()
        .flat_map(|(path, item)| {
            item.as_object().into_iter().flat_map(move |operations| {
                operations
                    .iter()
                    .filter(move |(_, operation)| {
                        path == "/panel/api/openapi.json"
                            || operation["tags"].as_array().is_some_and(|tags| {
                                tags.iter().any(|tag| {
                                    matches!(
                                        tag.as_str(),
                                        Some(
                                            "Authentication"
                                                | "Backup"
                                                | "Subscription Server"
                                                | "REALITY watch"
                                                | "MCP"
                                        )
                                    )
                                })
                            })
                    })
                    .map(move |(method, operation)| {
                        (
                            method.as_str(),
                            path.as_str(),
                            operation["operationId"].as_str().unwrap(),
                        )
                    })
            })
        })
        .collect::<BTreeSet<_>>();
    let implemented_openapi = SDK_ROUTES
        .iter()
        .filter_map(|(method, path, operation)| {
            operation.map(|operation| (*method, *path, operation))
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(documented.len(), 22);
    assert_eq!(documented, implemented_openapi);

    let snapshot: Value = serde_json::from_str(include_str!(
        "../spec/3x-ui-v3.13.0.remaining-http-routes.json"
    ))
    .unwrap();
    let source = snapshot["routes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|route| {
            (
                route["method"].as_str().unwrap(),
                route["path"].as_str().unwrap(),
            )
        })
        .collect::<BTreeSet<_>>();
    let implemented = SDK_ROUTES
        .iter()
        .map(|(method, path, _)| (*method, *path))
        .collect::<BTreeSet<_>>();
    assert_eq!(source.len(), 27);
    assert_eq!(source, implemented);
}
