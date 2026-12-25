use std::collections::BTreeSet;

use serde_json::Value;

const SDK_ROUTES: &[(&str, &str, Option<&str>)] = &[
    ("get", "/panel/api/clients/bulkDetach/{id}", Some("get_panel_api_clients_bulkDetach_id")),
    ("delete", "/panel/api/clients/del", Some("delete_panel_api_clients_del")),
    ("get", "/panel/api/clients/detachCandidates", Some("get_panel_api_clients_detachCandidates")),
    ("post", "/panel/api/clients/detachCandidates/freeze", Some("post_panel_api_clients_detachCandidates_freeze")),
    ("get", "/panel/api/clients/groups/clientPage", Some("get_panel_api_clients_groups_clientPage")),
    ("get", "/panel/api/clients/groups/subLinks/export", Some("get_panel_api_clients_groups_subLinks_export")),
    ("post", "/panel/api/clients/retireReplica", Some("post_panel_api_clients_retireReplica")),
    ("post", "/panel/api/clients/subLinks/lookup", Some("post_panel_api_clients_subLinks_lookup")),
    ("get", "/panel/api/clients/unattachedAudit", Some("get_panel_api_clients_unattachedAudit")),
    ("get", "/panel/api/clients/userSuggestions", Some("get_panel_api_clients_userSuggestions")),
    (
        "post",
        "/panel/api/clients/happLink/{id}",
        Some("post_panel_api_clients_happLink_id"),
    ),
    (
        "get",
        "/panel/api/clients/list",
        Some("get_panel_api_clients_list"),
    ),
    (
        "get",
        "/panel/api/clients/list/paged",
        Some("get_panel_api_clients_list_paged"),
    ),
    (
        "get",
        "/panel/api/clients/get/{email}",
        Some("get_panel_api_clients_get_email"),
    ),
    (
        "get",
        "/panel/api/clients/get/tgId/{tgId}",
        Some("get_panel_api_clients_get_tgId_tgId"),
    ),
    (
        "get",
        "/panel/api/clients/traffic/{email}",
        Some("get_panel_api_clients_traffic_email"),
    ),
    (
        "get",
        "/panel/api/clients/subLinks/{subId}",
        Some("get_panel_api_clients_subLinks_subId"),
    ),
    (
        "get",
        "/panel/api/clients/links/{email}",
        Some("get_panel_api_clients_links_email"),
    ),
    (
        "post",
        "/panel/api/clients/add",
        Some("post_panel_api_clients_add"),
    ),
    (
        "post",
        "/panel/api/clients/update/{email}",
        Some("post_panel_api_clients_update_email"),
    ),
    (
        "post",
        "/panel/api/clients/del/{email}",
        Some("post_panel_api_clients_del_email"),
    ),
    (
        "post",
        "/panel/api/clients/{email}/attach",
        Some("post_panel_api_clients_email_attach"),
    ),
    (
        "post",
        "/panel/api/clients/{email}/detach",
        Some("post_panel_api_clients_email_detach"),
    ),
    (
        "post",
        "/panel/api/clients/{email}/externalLinks",
        Some("post_panel_api_clients_email_externalLinks"),
    ),
    (
        "get",
        "/panel/api/clients/export",
        Some("get_panel_api_clients_export"),
    ),
    (
        "post",
        "/panel/api/clients/import",
        Some("post_panel_api_clients_import"),
    ),
    (
        "post",
        "/panel/api/clients/delOrphans",
        Some("post_panel_api_clients_delOrphans"),
    ),
    (
        "post",
        "/panel/api/clients/resetAllTraffics",
        Some("post_panel_api_clients_resetAllTraffics"),
    ),
    (
        "post",
        "/panel/api/clients/delDepleted",
        Some("post_panel_api_clients_delDepleted"),
    ),
    (
        "post",
        "/panel/api/clients/bulkAdjust",
        Some("post_panel_api_clients_bulkAdjust"),
    ),
    (
        "post",
        "/panel/api/clients/bulkEnable",
        Some("post_panel_api_clients_bulkEnable"),
    ),
    (
        "post",
        "/panel/api/clients/bulkDisable",
        Some("post_panel_api_clients_bulkDisable"),
    ),
    (
        "post",
        "/panel/api/clients/bulkDel",
        Some("post_panel_api_clients_bulkDel"),
    ),
    (
        "post",
        "/panel/api/clients/bulkCreate",
        Some("post_panel_api_clients_bulkCreate"),
    ),
    (
        "post",
        "/panel/api/clients/bulkAttach",
        Some("post_panel_api_clients_bulkAttach"),
    ),
    (
        "post",
        "/panel/api/clients/bulkDetach",
        Some("post_panel_api_clients_bulkDetach"),
    ),
    (
        "post",
        "/panel/api/clients/bulkResetTraffic",
        Some("post_panel_api_clients_bulkResetTraffic"),
    ),
    (
        "post",
        "/panel/api/clients/resetTraffic/{email}",
        Some("post_panel_api_clients_resetTraffic_email"),
    ),
    (
        "post",
        "/panel/api/clients/updateTraffic/{email}",
        Some("post_panel_api_clients_updateTraffic_email"),
    ),
    (
        "post",
        "/panel/api/clients/ips/{email}",
        Some("post_panel_api_clients_ips_email"),
    ),
    (
        "post",
        "/panel/api/clients/clearIps/{email}",
        Some("post_panel_api_clients_clearIps_email"),
    ),
    (
        "post",
        "/panel/api/clients/hwids/{email}",
        Some("post_panel_api_clients_hwids_email"),
    ),
    (
        "delete",
        "/panel/api/clients/hwids/{email}",
        Some("delete_panel_api_clients_hwids_email"),
    ),
    (
        "delete",
        "/panel/api/clients/hwids/{email}/{id}",
        Some("delete_panel_api_clients_hwids_email_id"),
    ),
    (
        "post",
        "/panel/api/clients/onlines",
        Some("post_panel_api_clients_onlines"),
    ),
    (
        "post",
        "/panel/api/clients/onlinesByGuid",
        Some("post_panel_api_clients_onlinesByGuid"),
    ),
    (
        "post",
        "/panel/api/clients/clientIpsByGuid",
        Some("post_panel_api_clients_clientIpsByGuid"),
    ),
    (
        "post",
        "/panel/api/clients/activeInbounds",
        Some("post_panel_api_clients_activeInbounds"),
    ),
    (
        "post",
        "/panel/api/clients/lastOnline",
        Some("post_panel_api_clients_lastOnline"),
    ),
    (
        "get",
        "/panel/api/clients/groups",
        Some("get_panel_api_clients_groups"),
    ),
    (
        "get",
        "/panel/api/clients/groups/{name}/emails",
        Some("get_panel_api_clients_groups_name_emails"),
    ),
    (
        "post",
        "/panel/api/clients/groups/create",
        Some("post_panel_api_clients_groups_create"),
    ),
    (
        "post",
        "/panel/api/clients/groups/rename",
        Some("post_panel_api_clients_groups_rename"),
    ),
    (
        "post",
        "/panel/api/clients/groups/delete",
        Some("post_panel_api_clients_groups_delete"),
    ),
    (
        "post",
        "/panel/api/clients/groups/resetTraffic",
        Some("post_panel_api_clients_groups_resetTraffic"),
    ),
    (
        "post",
        "/panel/api/clients/groups/bulkAdd",
        Some("post_panel_api_clients_groups_bulkAdd"),
    ),
    (
        "post",
        "/panel/api/clients/groups/bulkRemove",
        Some("post_panel_api_clients_groups_bulkRemove"),
    ),
    (
        "delete",
        "/panel/api/clients/wireguardDevices/{deviceId}",
        Some("delete_panel_api_clients_wireguardDevices_deviceId"),
    ),
    (
        "get",
        "/panel/api/clients/attachCandidates",
        Some("get_panel_api_clients_attachCandidates"),
    ),
    (
        "get",
        "/panel/api/clients/bulkAttach/{id}",
        Some("get_panel_api_clients_bulkAttach_id"),
    ),
    (
        "get",
        "/panel/api/clients/get",
        Some("get_panel_api_clients_get"),
    ),
    (
        "get",
        "/panel/api/clients/get/subId/{subId}",
        Some("get_panel_api_clients_get_subId_subId"),
    ),
    (
        "get",
        "/panel/api/clients/usageHistory/{email}",
        Some("get_panel_api_clients_usageHistory_email"),
    ),
    (
        "get",
        "/panel/api/clients/wireguardDevices",
        Some("get_panel_api_clients_wireguardDevices"),
    ),
    (
        "patch",
        "/panel/api/clients/wireguardDevices/{deviceId}",
        Some("patch_panel_api_clients_wireguardDevices_deviceId"),
    ),
    (
        "post",
        "/panel/api/clients/del",
        Some("post_panel_api_clients_del"),
    ),
    (
        "post",
        "/panel/api/clients/groups/{name}/hosts",
        Some("post_panel_api_clients_groups_name_hosts"),
    ),
    (
        "post",
        "/panel/api/clients/hwids/{email}/{id}/block",
        Some("post_panel_api_clients_hwids_email_id_block"),
    ),
    (
        "post",
        "/panel/api/clients/renewalPreview",
        Some("post_panel_api_clients_renewalPreview"),
    ),
    (
        "post",
        "/panel/api/clients/update",
        Some("post_panel_api_clients_update"),
    ),
    (
        "post",
        "/panel/api/clients/wireguardDevices",
        Some("post_panel_api_clients_wireguardDevices"),
    ),
    (
        "put",
        "/panel/api/clients/wireguardDevices/limit",
        Some("put_panel_api_clients_wireguardDevices_limit"),
    ),
];

/// Compares the SDK route inventory with both tagged `OpenAPI` operations and Go-router snapshots.
/// Source-only routes are checked separately so omissions in `OpenAPI` cannot hide SDK gaps.
#[test]
fn sdk_covers_openapi_and_source_routes() {
    let openapi: Value =
        serde_json::from_str(include_str!("../../spec/3x-ui-v3.13.0.openapi.json")).unwrap();
    let paths = openapi["paths"].as_object().unwrap();
    let documented = paths
        .iter()
        .flat_map(|(path, item)| {
            item.as_object().into_iter().flat_map(move |operations| {
                operations
                    .iter()
                    .filter(|(_, operation)| {
                        operation["tags"]
                            .as_array()
                            .is_some_and(|tags| tags.iter().any(|tag| tag == "Clients"))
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
    assert_eq!(documented.len(), 72);
    assert_eq!(documented, implemented_openapi);

    let source: Value =
        serde_json::from_str(include_str!("../../spec/3x-ui-v3.13.0.clients-routes.json")).unwrap();
    let source_routes = source["routes"]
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
    let implemented_routes = SDK_ROUTES
        .iter()
        .map(|(method, path, _)| (*method, *path))
        .collect::<BTreeSet<_>>();
    assert_eq!(source_routes.len(), 72);
    assert_eq!(source_routes, implemented_routes);
}
