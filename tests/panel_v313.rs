//! Panel v3.13 wire fixtures. All requests stay on loopback.

use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path, query_param},
};
use xui_rs::{
    BulkAdjustRequest, Client, ClientConfig, ClientCreateRequest, DetachSelection, ErrorKind,
    InboundConfig, InboundProtocol, NodeConfigEncoding, TrafficPolicy,
};

fn panel(server: &MockServer) -> Client {
    Client::builder(format!("{}/nested/path/", server.uri()))
        .unwrap()
        .bearer_token("fixture")
        .build()
        .unwrap()
}

fn master(server: &MockServer) -> Client {
    Client::builder(format!("{}/nested/path/", server.uri()))
        .unwrap()
        .bearer_token("fixture")
        .node_push(NodeConfigEncoding::Identity)
        .build()
        .unwrap()
}

fn ok(obj: Value) -> ResponseTemplate {
    let mut envelope = json!({"success":true});
    envelope["obj"] = obj;
    ResponseTemplate::new(200).set_body_json(envelope)
}

async fn route(server: &MockServer, verb: &str, suffix: &str, object: Value) {
    Mock::given(method(verb))
        .and(path(format!("/nested/path/panel/api/{suffix}")))
        .and(header("Authorization", "Bearer fixture"))
        .respond_with(ok(object))
        .expect(1)
        .mount(server)
        .await;
}

#[tokio::test]
async fn writes_preserve_local_progress_and_null() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.clients();
    route(&server, "POST", "clients/add", Value::Null).await;
    let request = ClientCreateRequest::new(ClientConfig::new("test"), vec![1]);
    assert!(api.create_detailed(&request).await.unwrap().is_none());
    route(&server,"POST","clients/bulkAdjust",json!({"adjusted":1,"skippedCount":17,"skipped":[{"email":"private","reason":"partial"}],"nodePending":true,"nodeResults":[{"nodeId":2,"status":"pending","reason":"timeout"}],"deletePendingReason":"offline"})).await;
    let report = api
        .bulk_adjust_detailed(&BulkAdjustRequest::default())
        .await
        .unwrap();
    assert_eq!(
        (
            report.local.adjusted,
            report.local.skipped.len(),
            report.skipped_count
        ),
        (1, 1, Some(17))
    );
    assert!(report.propagation.needs_reconciliation());
    assert_eq!(
        report.propagation.node_results.as_ref().unwrap()[0].node_id,
        2
    );
    assert!(!format!("{report:?}").contains("private"));
    route(
        &server,
        "POST",
        "clients/test/attach",
        json!({"nodeResults":[{"status":"failed","nodeId":1}]}),
    )
    .await;
    assert!(
        api.attach_detailed("test", &[1])
            .await
            .unwrap()
            .unwrap()
            .needs_reconciliation()
    );
    route(
        &server,
        "POST",
        "clients/test/detach",
        json!({"nodeResults":[]}),
    )
    .await;
    assert!(
        api.detach_detailed("test", &[1])
            .await
            .unwrap()
            .unwrap()
            .node_results
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn selection_is_distinct_from_the_email_operation() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.clients();
    route(
        &server,
        "POST",
        "clients/detachCandidates/freeze",
        json!({"scopeToken":"private","total":2}),
    )
    .await;
    let scope = api.freeze_detach(8).await.unwrap();
    assert!(!format!("{scope:?}").contains("private"));
    Mock::given(path("/nested/path/panel/api/clients/detachCandidates"))
        .and(query_param("inboundId", "8"))
        .and(query_param("scopeToken", "private"))
        .respond_with(ok(json!({"items":[],"total":2,"attached":2})))
        .expect(1)
        .mount(&server)
        .await;
    api.detach_candidates(8, 1, "", Some(&scope.scope_token))
        .await
        .unwrap();
    let selection = DetachSelection::AllMatching {
        scope_token: scope.scope_token,
        excluded_client_ids: vec![11],
    };
    Mock::given(method("POST")).and(path("/nested/path/panel/api/clients/bulkDetach"))
        .and(body_json(json!({"inboundIds":[8],"requestId":"cfb3fc19-b22b-4fdc-ad84-04e6dc932748","selection":{"mode":"allMatching","scopeToken":"private","excludedClientIds":[11]}})))
        .respond_with(ok(json!({"jobId":"cfb3fc19-b22b-4fdc-ad84-04e6dc932748"}))).expect(1).mount(&server).await;
    assert!(api.start_bulk_detach("", 8, &selection).await.is_err());
    let job = api
        .start_bulk_detach("cfb3fc19-b22b-4fdc-ad84-04e6dc932748", 8, &selection)
        .await
        .unwrap();
    route(&server,"GET","clients/bulkDetach/cfb3fc19%2Db22b%2D4fdc%2Dad84%2D04e6dc932748",json!({"running":false,"processed":1,"total":1,"result":{"detached":1,"skipped":0,"errors":0,"nodePending":true}})).await;
    let status = api.bulk_detach_status(&job.job_id).await.unwrap();
    assert_eq!(status.result.unwrap().node_pending, Some(true));
    assert!(api.bulk_detach_status("..").await.is_err());
    route(
        &server,
        "POST",
        "clients/bulkDetach",
        json!({"detached":["test"],"skipped":null,"errors":[]}),
    )
    .await;
    assert_eq!(
        api.bulk_detach(&["test"], &[8]).await.unwrap().detached,
        ["test"]
    );
}

#[tokio::test]
async fn stale_scope_and_lookup_errors_do_not_become_empty_success() {
    let server = MockServer::start().await;
    let client = panel(&server);
    for suffix in ["bulkDetach", "subLinks/lookup"] {
        Mock::given(method("POST"))
            .and(path(format!("/nested/path/panel/api/clients/{suffix}")))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"success":false,"msg":"expired"})),
            )
            .expect(1)
            .mount(&server)
            .await;
    }
    assert!(
        client
            .clients()
            .start_bulk_detach(
                "cfb3fc19-b22b-4fdc-ad84-04e6dc932748",
                1,
                &DetachSelection::Explicit {
                    client_ids: vec![3]
                }
            )
            .await
            .is_err()
    );
    assert!(
        client
            .clients()
            .lookup_sub_links(&["test".into()])
            .await
            .is_err()
    );
    route(
        &server,
        "GET",
        "clients/bulkDetach/expired",
        json!({"running":false,"processed":1,"total":2,"error":"expired","result":null}),
    )
    .await;
    assert!(
        client
            .clients()
            .bulk_detach_status("expired")
            .await
            .unwrap()
            .result
            .is_none()
    );
}

#[tokio::test]
async fn node_delete_fences_are_not_panel_deletes() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let node = master(&server);
    assert!(
        client
            .clients()
            .delete_bound("a/b", "secret", 9)
            .await
            .is_err()
    );
    let base = "/nested/path/panel/api/clients/del";
    Mock::given(method("POST"))
        .and(path(base))
        .and(query_param("keepTraffic", "1"))
        .and(query_param("email", "a/b"))
        .respond_with(ok(Value::Null))
        .expect(1)
        .mount(&server)
        .await;
    client
        .clients()
        .delete_detailed("a/b", TrafficPolicy::Keep)
        .await
        .unwrap();
    Mock::given(method("GET"))
        .and(query_param("deleteBinding", "secret"))
        .and(header("x-3x-master-push", "1"))
        .respond_with(ok(json!({"deleteRecordId":9,"deleteVersion":"v"})))
        .expect(1)
        .mount(&server)
        .await;
    let binding = node
        .clients()
        .delete_binding("a/b", "secret")
        .await
        .unwrap();
    Mock::given(method("DELETE"))
        .and(path(base))
        .and(query_param("recordId", "9"))
        .and(query_param("identity", "secret"))
        .and(header("x-3x-master-push", "1"))
        .respond_with(ok(
            json!({"deleteOutcome":"pending","deletePendingReason":"offline"}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    assert!(
        node.clients()
            .delete_bound("a/b", "secret", binding.delete_record_id)
            .await
            .unwrap()
            .unwrap()
            .needs_reconciliation()
    );
    Mock::given(method("POST"))
        .and(header("x-3x-master-guid", "owner"))
        .and(header("x-3x-master-push", "1"))
        .and(body_json(
            json!({"masterGuid":"owner","email":"a/b","identity":"secret"}),
        ))
        .respond_with(ok(
            json!({"retireOutcome":"conflict","retireConflict":"identity"}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(
        node.clients()
            .retire_replica("a/b", "secret", "owner")
            .await
            .unwrap()
            .retire_outcome,
        "conflict"
    );
}

fn inbound() -> Value {
    let mut row = json!(InboundConfig::new(InboundProtocol::Wireguard, 51820));
    row["id"] = json!(7);
    row["settings"] = json!({"peers":[{"privateKey":"sensitive"}]});
    row
}

async fn export(data: &str, limit: usize) -> xui_rs::Result<Vec<xui_rs::InboundInfoPage>> {
    let server = MockServer::start().await;
    let client = Client::builder(server.uri())
        .unwrap()
        .bearer_token("test")
        .download_body_limit(limit)
        .build()
        .unwrap();
    Mock::given(path("/panel/api/inbounds/7/peerExport"))
        .respond_with(ResponseTemplate::new(200).set_body_string(data))
        .expect(1)
        .mount(&server)
        .await;
    client.inbounds().peer_export(7).await
}

#[tokio::test]
async fn peer_export_requires_a_complete_snapshot() {
    let page = |offset, total| {
        format!(
            "{}\n",
            json!({"inbound":inbound(),"peerOffset":offset,"totalPeers":total})
        )
    };
    let first = page(0, 2);
    let all = first.clone() + &page(1, 2);
    assert_eq!(export(&all, all.len()).await.unwrap().len(), 2);
    for body in [
        first.clone(),
        first.clone() + &page(0, 2),
        first + &page(1, 3),
        all.trim_end().into(),
        "sensitive\n".into(),
        page(0, 0),
    ] {
        let error = export(&body, 100_000).await.unwrap_err();
        assert!(!format!("{error:?}").contains("sensitive"));
    }
    assert_eq!(
        export(&all, 32).await.unwrap_err().kind(),
        ErrorKind::ResponseTooLarge
    );
}

#[tokio::test]
async fn topology_parts_require_an_exact_echo() {
    for status in [200, 201, 409] {
        let server = MockServer::start().await;
        let client = panel(&server);
        let token = "sensitive";
        Mock::given(query_param("structureMode","parts-v1")).and(query_param("omitLastOnline","1")).and(query_param("structureRevision","prev"))
            .respond_with(ok(json!({"version":1,"revision":"now","structureRevision":"new","structure":{"inboundRefs":[{"id":7,"token":token}],"attachments":[]},"clients":[],"inboundTraffic":[],"activeInboundTree":{},"onlineTree":{},"onlineEmails":[]}))).expect(1).mount(&server).await;
        let snapshot = client
            .inbounds()
            .traffic_snapshot_parts(Some("r"), Some("prev"), true)
            .await
            .unwrap();
        let refs = snapshot.structure.unwrap().inbound_refs.unwrap();
        let reply = match status {
            200 => ok(inbound()).insert_header("X-3x-Snapshot-Part-Token", token),
            201 => ok(inbound()).insert_header("X-3x-Snapshot-Part-Token", "wrong"),
            _ => ResponseTemplate::new(409).set_body_json(json!({"code":"SNAPSHOT_PART_STALE"})),
        };
        Mock::given(query_param("structurePart", "7"))
            .and(query_param("partToken", token))
            .respond_with(reply)
            .expect(1)
            .mount(&server)
            .await;
        let result = client.inbounds().traffic_snapshot_part(&refs[0]).await;
        if status == 200 {
            assert_eq!(result.unwrap().id, 7);
        } else {
            let error = result.unwrap_err();
            if status == 409 {
                assert_eq!(error.kind(), ErrorKind::HttpStatus);
            }
            assert!(!format!("{error:?}").contains(token));
        }
    }

    let server = MockServer::start().await;
    let client = delayed_panel(&server, 1).await;
    let part = serde_json::from_value(json!({"id":7,"token":"private-part"})).unwrap();
    let error = client
        .inbounds()
        .traffic_snapshot_part(&part)
        .await
        .unwrap_err();
    assert_redacted_timeout(&error);
}

#[tokio::test]
async fn move_confirmation_is_explicit_and_peer_access_is_separate() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.inbounds();
    route(&server,"POST","inbounds/move/7/preview",json!({"snapshotDigest":"private","targetNodeId":3,"sourceNodeId":0,"inboundId":7,"clientCount":2,"port":443,"sourceAddress":"","sourceName":"","targetAddress":"","targetName":"","wasEnabled":true})).await;
    let preview = api.preview_move(7, 3).await.unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
    Mock::given(method("POST")).and(path("/nested/path/panel/api/inbounds/move/7/reserve")).and(body_json(json!({"destinationId":3,"snapshotDigest":"private"})))
        .respond_with(ok(json!({"inboundId":7,"operationId":"op","phase":"reserved","step":"","sourceNodeId":0,"targetNodeId":3}))).expect(1).mount(&server).await;
    let status = api.reserve_move(&preview).await.unwrap();
    assert!(!format!("{preview:?}").contains("private"));
    assert_eq!(server.received_requests().await.unwrap().len(), 2);
    for op in ["start", "cancel", "recover"] {
        route(
            &server,
            "POST",
            &format!("inbounds/move/operation/op/{op}"),
            Value::Null,
        )
        .await;
    }
    api.start_move(&status.operation_id).await.unwrap();
    api.cancel_move("op").await.unwrap();
    api.recover_move("op").await.unwrap();
    assert!(api.start_move("..").await.is_err());
    route(&server, "GET", "inbounds/move/7/status", Value::Null).await;
    assert!(api.move_status(7).await.unwrap().is_none());
    route(&server, "POST", "inbounds/move/enroll/7", Value::Null).await;
    api.enroll_move(7).await.unwrap();
    Mock::given(path("/nested/path/panel/api/inboundMovePeer/identity"))
        .respond_with(ResponseTemplate::new(403))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(
        client
            .inbound_move_peer()
            .identity()
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::Forbidden
    );
}

#[tokio::test]
async fn peer_protocol_and_master_routing() {
    let server = MockServer::start().await;
    let client = master(&server);
    let api = client.inbound_move_peer();
    let request = xui_rs::InboundMovePeerRequest::default();
    let status = json!({"peer":{"guid":"fixture","incarnation":"i","version":1},"operationId":"x","inboundId":7,"epoch":1,"role":"source","resource":"inbound","snapshotDigest":"secret","keepDisabled":true,"active":true});
    for op in ["reserve", "apply", "status", "preflight", "enroll"] {
        route(
            &server,
            "POST",
            &format!("inboundMovePeer/{op}"),
            status.clone(),
        )
        .await;
    }
    api.preflight(&request).await.unwrap();
    api.reserve(&request).await.unwrap();
    api.apply(&request).await.unwrap();
    api.status(&request).await.unwrap();
    api.enroll(&request).await.unwrap();
    route(&server,"POST","inboundMovePeer/recoveryStatus",json!({"peer":status["peer"],"evidence":{"coordinatorGuid":"a","coordinatorIncarnation":"b","participantIncarnation":"c","inboundId":7,"highWaterEpoch":1,"keepDisabled":false,"active":false,"recoveryRequired":false}})).await;
    api.recovery_status(&xui_rs::InboundMovePeerRecoveryRequest::default())
        .await
        .unwrap();
    route(&server, "POST", "xray/masterRouting", json!({"hash":"abc"})).await;
    client
        .xray_settings()
        .apply_master_routing("owner", &[json!({"newRule":true})])
        .await
        .unwrap();
    route(&server, "POST", "inbounds/7/guardedRemark", Value::Null).await;
    client
        .inbounds()
        .guarded_remark(7, "expected", "ok", &["a".into(), "b".into()])
        .await
        .unwrap();
    route(&server, "POST", "server/dropDepletedSessions", Value::Null).await;
    client
        .server()
        .drop_depleted_sessions("receiver", &["a".into()])
        .await
        .unwrap();
}

#[tokio::test]
async fn mcp_get_is_not_an_event_stream() {
    for status in [404, 405, 401, 403, 200] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/nested/path/panel/api/mcp"))
            .and(header("X-Requested-With", "XMLHttpRequest"))
            .respond_with(ResponseTemplate::new(status))
            .expect(1)
            .mount(&server)
            .await;
        let result = panel(&server).mcp().probe_get().await;
        if matches!(status, 404 | 405) {
            assert_eq!(result.unwrap().as_u16(), status);
        } else {
            assert!(result.is_err());
        }
    }
}

#[tokio::test]
async fn routing_and_openvpn_preserve_unknown_fields() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.xray_settings();
    let rules = json!([{"future":{"enabled":false}}]);
    for verb in ["GET", "POST"] {
        route(
            &server,
            verb,
            "nodes/routing",
            json!({"rules":rules,"nodeIds":[7],"hash":"v"}),
        )
        .await;
    }
    let routing = client.nodes().routing().await.unwrap();
    let saved = client
        .nodes()
        .set_routing(routing.rules.as_array().unwrap(), &routing.node_ids)
        .await
        .unwrap();
    assert_eq!(saved.rules, rules);
    route(&server, "GET", "xray/masterRouting", json!([])).await;
    api.master_routing().await.unwrap();
    route(&server, "POST", "xray/masterRouting/remove", Value::Null).await;
    api.remove_master_routing("owner").await.unwrap();
    route(
        &server,
        "POST",
        "xray/parseOutboundLink",
        json!({"extra":{"secret":"private"}}),
    )
    .await;
    let config = api.parse_outbound_link("private", true).await.unwrap();
    assert_eq!(config.as_value()["extra"]["secret"], "private");
    assert!(!format!("{config:?}").contains("private"));
    route(
        &server,
        "GET",
        "xray/openvpnStatus",
        json!({"vpn":{"state":"running"}}),
    )
    .await;
    assert_eq!(api.openvpn_status().await.unwrap()["vpn"].state, "running");
    route(
        &server,
        "POST",
        "xray/openvpnPreflight",
        json!({"entries":[],"truncated":false,"validated":false,"inspected":true}),
    )
    .await;
    let profile = xui_rs::OpenVpnProfile::default();
    api.openvpn_preflight(&profile).await.unwrap();
    route(&server, "POST", "xray/reconnectOpenVPN", Value::Null).await;
    api.reconnect_openvpn("vpn").await.unwrap();
}

#[tokio::test]
async fn frozen_group_updates_and_sensitive_export() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.clients();
    route(
        &server,
        "GET",
        "clients/groups/clientPage",
        json!({"total":1,"items":[],"maxId":10,"scopeToken":"private"}),
    )
    .await;
    let mut query = xui_rs::GroupPageQuery::default();
    query.group = "demo".into();
    query.freeze = Some(true);
    let page = api.group_client_page(&query).await.unwrap();
    let selection = xui_rs::GroupSelection::AllMatching {
        scope_token: page.scope_token.unwrap(),
        excluded_client_ids: vec![8],
        search: "x".into(),
    };
    assert_eq!(
        json!(selection),
        json!({"mode":"allMatching","scopeToken":"private","excludedClientIds":[8],"search":"x"})
    );
    for action in ["bulkAdd", "bulkRemove"] {
        route(
            &server,
            "POST",
            &format!("clients/groups/{action}"),
            json!({"affected":1}),
        )
        .await;
    }
    api.group_bulk_add("demo", &selection).await.unwrap();
    api.group_bulk_remove("demo", &selection).await.unwrap();
    Mock::given(method("GET"))
        .and(query_param("group", "named + group"))
        .and(path(
            "/nested/path/panel/api/clients/groups/subLinks/export",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_raw("name\tprivate\n", "text/plain"))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(
        api.group_sub_links_tsv("named + group").await.unwrap(),
        b"name\tprivate\n"
    );
    route(&server, "POST", "clients/subLinks/lookup", json!([])).await;
    assert!(
        api.lookup_sub_links(&["unknown".into()])
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn inbound_reads_and_guarded_replacement() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.inbounds();
    route(&server,"GET","inbounds/7/clients",json!({"items":null,"available":false,"stale":true,"revision":"changed","observedAt":0,"page":1,"pageSize":10,"total":0,"hasMore":false})).await;
    assert!(
        api.clients(7, &xui_rs::InboundClientQuery::default())
            .await
            .unwrap()
            .stale
    );
    route(
        &server,
        "GET",
        "inbounds/7/mixedLinks",
        json!({"accounts":[{"user":"u","pass":"private","number":1}],"endpoints":[]}),
    )
    .await;
    assert!(!format!("{:?}", api.mixed_links(7).await.unwrap()).contains("private"));
    route(
        &server,
        "POST",
        "inbounds/checkTag",
        json!({"loopbackRefs":0,"routingRefs":1,"reason":"in-use","unchanged":false,"valid":false}),
    )
    .await;
    assert!(!api.check_tag(7, "new").await.unwrap().valid);
    Mock::given(method("POST"))
        .and(query_param("clearFallbacks", "true"))
        .respond_with(ok(inbound()))
        .expect(1)
        .mount(&server)
        .await;
    api.update_clearing_fallbacks(7, &InboundConfig::new(InboundProtocol::Wireguard, 51820))
        .await
        .unwrap();
    Mock::given(method("GET"))
        .and(query_param("inboundId", "7"))
        .respond_with(ok(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    assert!(api.links_for(7).await.unwrap().is_empty());
}

#[tokio::test]
async fn detailed_reads_preserve_false_and_zero() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let row = json!({"id":7,"routingHash":"hash","sharedRouting":true,"telemetry":{"sampleAgeMillis":0,"sampledAt":5},"onlineObservation":{"status":"fresh","synced":1,"total":2}});
    route(&server, "GET", "nodes/list", json!([row])).await;
    route(&server, "GET", "nodes/get/7", row).await;
    assert!(client.nodes().list_detailed().await.unwrap()[0].shared_routing);
    let details = client.nodes().get_detailed(7).await.unwrap();
    assert_eq!(details.telemetry.unwrap().sample_age_millis, Some(0));
    let options: xui_rs::PanelOptions =
        serde_json::from_value(json!({"clientTrafficAlertMB":0,"subHwidManualImportOnPage":false}))
            .unwrap();
    assert_eq!(
        json!(options),
        json!({"clientTrafficAlertMB":0,"subHwidManualImportOnPage":false})
    );
    let report: xui_rs::ClientNodeApplyResponse =
        serde_json::from_value(json!({"nodeResults":null})).unwrap();
    assert!(report.node_results.is_none());
}

#[tokio::test]
async fn failed_client_report_retains_progress_without_logging_payload() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let body = json!({
        "success": false, "msg": "private rejection",
        "obj": {
            "nodePending": true, "adjusted": 1, "skippedCount": 21,
            "nodeResults": [{"nodeId": 3, "status": "failed", "reason": "private"}]
        }
    });
    Mock::given(method("POST"))
        .and(path("/nested/path/panel/api/clients/bulkAdjust"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(2)
        .mount(&server)
        .await;
    let api = client.clients();
    let request = BulkAdjustRequest::default();
    let original = api.bulk_adjust(&request).await.unwrap_err();
    assert_eq!(original.kind(), ErrorKind::Api);
    let xui_rs::Error::Api { url, message, .. } = original else {
        panic!("existing reconciliation handler was bypassed");
    };
    assert_eq!(url.path(), "/nested/path/panel/api/clients/bulkAdjust");
    assert_eq!(message, "private rejection");

    let err = api.bulk_adjust_detailed(&request).await.unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Api);
    assert!(!format!("{err:?} {err}").contains("private"));
    let xui_rs::Error::ClientWrite { report, .. } = err else {
        panic!("missing report")
    };
    assert!(report.propagation.needs_reconciliation());
    assert_eq!(report.rejection_message(), "private rejection");
    assert!(!format!("{report:?}").contains("private"));
    assert_eq!(report.details["adjusted"], 1);
    assert_eq!(report.details["skippedCount"], 21);
}

#[tokio::test]
async fn only_detailed_writes_opt_into_partial_rejections() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.clients();
    let body = json!({"success": false, "msg": "rejected", "obj": {"nodePending": true}});
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(6)
        .mount(&server)
        .await;
    let request = ClientCreateRequest::new(ClientConfig::new("test"), vec![7]);
    let policy = TrafficPolicy::Keep;
    let config = &request.client;
    for error in [
        api.create(&request).await.unwrap_err(),
        api.update("test", config).await.unwrap_err(),
        api.delete_with_policy("test", policy).await.unwrap_err(),
    ] {
        assert!(matches!(error, xui_rs::Error::Api { .. }));
    }
    for error in [
        api.create_detailed(&request).await.unwrap_err(),
        api.update_detailed("test", config, &[7]).await.unwrap_err(),
        api.delete_detailed("test", policy).await.unwrap_err(),
    ] {
        assert!(matches!(error, xui_rs::Error::ClientWrite { .. }));
    }
}

#[tokio::test]
async fn group_bulk_writes_send_exactly_one_target_scope() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.clients();
    let mut request = BulkAdjustRequest::default();
    assert!(api.adjust_group("g", "", &request).await.is_err());
    request.emails.push("email".into());
    assert!(api.adjust_group("g", "scope", &request).await.is_err());
    request.emails.clear();
    route(
        &server,
        "POST",
        "clients/bulkAdjust",
        json!({"adjusted":2,"skippedCount":20,"skipped":[]}),
    )
    .await;
    let report = api.adjust_group("g", "scope", &request).await.unwrap();
    assert_eq!(report.skipped_count, Some(20));
    assert!(
        api.delete_group_members("g", "", TrafficPolicy::Delete)
            .await
            .is_err()
    );
    route(
        &server,
        "POST",
        "clients/bulkDel",
        json!({"deleted":1,"skippedCount":1}),
    )
    .await;
    api.delete_group_members("g", "scope", TrafficPolicy::Keep)
        .await
        .unwrap();
    for req in server.received_requests().await.unwrap() {
        let obj: Value = req.body_json().unwrap();
        assert_eq!(obj["scopeToken"], "scope");
        assert_eq!(obj["group"], "g");
        assert!(obj.get("emails").is_none());
    }
}

fn saved_options() -> Value {
    json!({
        "clientTrafficAlertMB": 8192, "clientTrafficAlertMinutes": 15,
        "inboundListOrder": "protocol", "subHwidManualImportOnPage": true
    })
}

#[tokio::test]
async fn partial_settings_preserve_omissions_and_send_explicit_resets() {
    let server = MockServer::start().await;
    let client = panel(&server);
    route(&server, "POST", "setting/all", saved_options()).await;
    route(&server, "POST", "setting/update", Value::Null).await;
    let options = serde_json::from_value(json!({
        "clientTrafficAlertMB": 0, "inboundListOrder": "", "subHwidManualImportOnPage": false
    }))
    .unwrap();
    let mut update = xui_rs::PanelSettingsUpdate {
        clear_smtp_password: true,
        ..xui_rs::PanelSettingsUpdate::default()
    };
    update.settings.display.page_size = 50;
    client
        .settings()
        .update_detailed(&update, &options)
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();
    let body: Value = requests[1].body_json().unwrap();
    assert_eq!(body["clientTrafficAlertMB"], 0);
    assert_eq!(body["clientTrafficAlertMinutes"], 15);
    assert_eq!(body["inboundListOrder"], "");
    assert_eq!(body["subHwidManualImportOnPage"], false);
    assert_eq!(body["clearSmtpPassword"], true);
    assert_eq!(body["pageSize"], 50);
}

#[tokio::test]
async fn unsafe_settings_reads_block_the_replacement() {
    let mut missing = saved_options();
    let values = missing.as_object_mut().unwrap();
    values.remove("clientTrafficAlertMB").unwrap();
    let mut null = saved_options();
    null["inboundListOrder"] = Value::Null;
    let mut malformed = saved_options();
    malformed["subHwidManualImportOnPage"] = json!(42);
    for (response, expected) in [
        (ok(missing), ErrorKind::Decode),
        (ok(null), ErrorKind::Decode),
        (ok(malformed), ErrorKind::Decode),
        (ok(Value::Null), ErrorKind::MissingObject),
        (ResponseTemplate::new(403), ErrorKind::Forbidden),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/nested/path/panel/api/setting/all"))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        let client = panel(&server);
        let update = xui_rs::PanelSettingsUpdate::default();
        let error = client.settings().update(&update).await.unwrap_err();
        assert_eq!(error.kind(), expected);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn cloned_clients_keep_each_settings_read_next_to_its_write() {
    let server = MockServer::start().await;
    for (suffix, reply) in [("all", saved_options()), ("update", Value::Null)] {
        Mock::given(method("POST"))
            .and(path(format!("/nested/path/panel/api/setting/{suffix}")))
            .respond_with(ok(reply))
            .expect(2)
            .mount(&server)
            .await;
    }
    let client = panel(&server);
    let other = client.clone();
    let update = xui_rs::PanelSettingsUpdate::default();
    let (a, b) = tokio::join!(
        client.settings().update(&update),
        other.settings().update(&update)
    );
    a.unwrap();
    b.unwrap();
    let requests = server.received_requests().await.unwrap();
    let sequence: Vec<_> = requests
        .iter()
        .map(|r| r.url.path().rsplit('/').next().unwrap())
        .collect();
    assert_eq!(sequence, ["all", "update", "all", "update"]);
}

#[tokio::test]
async fn extended_reads_and_forms_use_panel_names() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.inbounds();
    route(&server, "GET", "inbounds/summary", json!([])).await;
    route(&server, "GET", "inbounds/catalog", json!([])).await;
    route(&server, "GET", "inbounds/options", json!([])).await;
    let page = json!({"inbound":inbound(),"peerOffset":0,"totalPeers":1});
    route(&server, "GET", "inbounds/7/info", page).await;
    api.summary().await.unwrap();
    api.catalog().await.unwrap();
    api.options_detailed().await.unwrap();
    assert_eq!(api.info(7, 1).await.unwrap().total_peers, 1);
    let suggestions = json!({"emails":["fixture"]});
    route(&server, "GET", "clients/userSuggestions", suggestions).await;
    let clients = client.clients();
    clients.user_suggestions("fix").await.unwrap();
    let audit = json!({"items":[],"nextCursor":0,"hasMore":false});
    route(&server, "GET", "clients/unattachedAudit", audit).await;
    assert!(
        !clients
            .unattached_audit(0, 10, true)
            .await
            .unwrap()
            .has_more
    );
    let affected = json!({"affected":1});
    route(&server, "POST", "clients/groups/bulkAdd", affected).await;
    clients.group_add_inbound("demo", 7).await.unwrap();
    let update = ClientConfig::new("x");
    let patch = xui_rs::ClientPatch::default();
    route(&server, "POST", "clients/update/x", Value::Null).await;
    route(&server, "POST", "clients/update/y", Value::Null).await;
    clients.update_detailed("x", &update, &[7]).await.unwrap();
    clients.patch_detailed("y", &patch, &[]).await.unwrap();
    route(&server, "POST", "setting/all", saved_options()).await;
    route(&server, "POST", "setting/update", Value::Null).await;
    let settings = client.settings();
    let current = settings.all_detailed().await.unwrap();
    let update = xui_rs::PanelSettingsUpdate::new(current.view.settings);
    settings
        .update_detailed(&update, &current.options)
        .await
        .unwrap();
    route(&server, "POST", "xray/pia/reg", json!({})).await;
    client
        .xray_settings()
        .register_pia_with_renewal("test", "fixture", false)
        .await
        .unwrap();
    let cert = json!(["hash"]);
    route(&server, "POST", "server/getRemoteCertHash", cert).await;
    client
        .server()
        .remote_certificate_hashes_with_sni("example.org", "example.org", false)
        .await
        .unwrap();
    let requests = server.received_requests().await.unwrap();
    let body = |i: usize| String::from_utf8_lossy(&requests[i].body);
    assert!(body(requests.len() - 2).contains("autoRenew=false"));
    assert!(body(requests.len() - 1).contains("sni=example.org"));
}

#[tokio::test]
async fn observatory_is_encoded_once_per_form() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let api = client.subscription_balancers();
    let row = json!({"id":1,"observatory":{"interval":"5s","sampling":2}});
    route(&server, "GET", "sub-balancers", json!([row])).await;
    route(&server, "POST", "sub-balancers", row.clone()).await;
    route(&server, "POST", "sub-balancers/1", row).await;
    let input = xui_rs::SubscriptionBalancerInput::new("demo", vec![7]);
    let list = api.list_detailed().await.unwrap();
    let probe = list[0].observatory.as_ref().unwrap();
    api.create_with_observatory(&input, probe).await.unwrap();
    api.update_with_observatory(1, &input, probe).await.unwrap();
    for request in server.received_requests().await.unwrap().iter().skip(1) {
        let mut form = url::form_urlencoded::parse(&request.body);
        let (_, value) = form.find(|(k, _)| k == "observatory").unwrap();
        assert_eq!(serde_json::from_str::<Value>(&value).unwrap(), json!(probe));
    }
}

async fn delayed_panel(server: &MockServer, requests: u64) -> Client {
    use std::time::Duration;

    Mock::given(wiremock::matchers::any())
        .respond_with(ok(Value::Null).set_delay(Duration::from_secs(5)))
        .expect(requests)
        .mount(server)
        .await;
    Client::builder(format!("{}/nested/path/", server.uri()))
        .unwrap()
        .bearer_token("fixture")
        .node_push(NodeConfigEncoding::Identity)
        .timeout(Duration::from_millis(300))
        .build()
        .unwrap()
}

fn assert_redacted_timeout(error: &xui_rs::Error) {
    assert!(error.is_timeout());
    assert!(!format!("{error:?} {error}").contains("private"));
    let xui_rs::Error::Transport { source, url, .. } = error else {
        panic!("expected a transport error");
    };
    assert!(url.query().is_none());
    assert!(source.url().is_none());
}

#[tokio::test]
async fn scoped_query_timeouts_never_disclose_selection_or_binding_values() {
    let server = MockServer::start().await;
    let client = delayed_panel(&server, 4).await;
    let api = client.clients();
    let email = "private-email";
    let identity = "private-identity";
    let page = api.detach_candidates(7, 1, "private-filter", Some("private-scope"));
    assert_redacted_timeout(&page.await.unwrap_err());
    assert_redacted_timeout(&api.delete_binding(email, identity).await.unwrap_err());
    assert_redacted_timeout(&api.delete_bound(email, identity, 2).await.unwrap_err());
    assert_redacted_timeout(&api.group_sub_links_tsv("private-group").await.unwrap_err());
}

#[tokio::test]
async fn null_node_slots_preserve_the_fleet_and_other_observations() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let counts = json!({
        "activeCount":1,"clientCount":2,"depletedCount":0,"disabledCount":1,
        "inboundCount":1,"onlineCount":1
    });
    let body = json!({
        "fleet":counts, "master":{"counts":counts}, "nodes":[null,{"id":42}]
    });
    route(&server, "GET", "nodes/overview", body).await;
    let view = client.nodes().overview().await.unwrap();
    assert_eq!(view.fleet.client_count, 2);
    assert_eq!(view.master.counts.active_count, 1);
    assert!(view.nodes[0].is_none());
    assert_eq!(view.nodes[1].as_ref().unwrap().node.id, 42);
    let empty = json!({"fleet":counts,"master":{"counts":counts},"nodes":null});
    let view: xui_rs::NodeOverview = serde_json::from_value(empty).unwrap();
    assert!(view.nodes.is_empty());
}

#[tokio::test]
async fn legacy_activity_is_not_measured_inactivity() {
    let server = MockServer::start().await;
    let client = panel(&server);
    let activity = json!({"legacy":null,"idle":[],"active":["tag"],"partial":["\0"]});
    let body = json!({
        "version":1,"revision":"rev","clients":[],"inboundTraffic":[],
        "activeInboundTree":activity,"onlineTree":{},"onlineEmails":[],
        "lastOnlineMap":{}
    });
    let split: xui_rs::TrafficSnapshotParts = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(split.active_inbound_tree.get("legacy"), Some(&None));
    assert_eq!(split.active_inbound_tree["idle"], Some(vec![]));
    assert!(!split.active_inbound_tree.contains_key("absent"));
    route(&server, "GET", "inbounds/trafficSnapshot", body).await;
    route(&server, "POST", "clients/activeInbounds", activity).await;
    let snapshot = client.inbounds().traffic_snapshot(None).await.unwrap();
    let observed = client.clients().active_inbounds_by_guid().await.unwrap();
    assert_eq!(snapshot.active_inbound_tree, observed);
    assert!(!observed.contains_key("legacy"));
    assert!(observed["idle"].is_empty());
    assert_eq!(observed["active"], ["tag"]);
    assert_eq!(observed["partial"], ["\0"]);
}
