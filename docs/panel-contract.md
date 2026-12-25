# Tagged panel contract map

The [pinned source](../spec/README.md) contains 268 documented operations
on 251 paths. Comparing method and path gives 44 additions and no removals.
Forty existing operation documents changed directly. Resolving referenced
schemas also identifies three consumers outside that list. These are review
counts, including documentation edits. They do not count breaking changes.
The five controller-only operations remain separate.

Controller names below are relative to the
[tagged Go controller directory](https://github.com/MHSanaei/3x-ui/tree/v3.13.0/internal/web/controller).
The test column identifies the fixture or live suite to consult. Every route
is also checked against the per-domain inventories. Peer moves and replica
operations use fixtures. A live single-node test cannot establish distributed
convergence. See [clients](clients.md), [inbounds](inbounds.md),
[nodes](nodes.md), [settings](settings.md) and [authentication](authentication.md).

| Change | Method and path | Go source | SDK method | Test suite |
| --- | --- | --- | --- | --- |
| New | `GET /panel/api/clients/bulkDetach/{id}` | `client_detach_jobs.go` | `bulk_detach_status` | `panel_v313` |
| New | `DELETE /panel/api/clients/del` | `client.go` | `delete_bound` | `panel_v313` |
| New | `GET /panel/api/clients/detachCandidates` | `client_detach_jobs.go` | `detach_candidates` | `live` |
| New | `POST /panel/api/clients/detachCandidates/freeze` | `client_detach_jobs.go` | `freeze_detach` | `live` |
| New | `GET /panel/api/clients/groups/clientPage` | `group.go` | `group_client_page` | `panel_v313` |
| New | `GET /panel/api/clients/groups/subLinks/export` | `group.go` | `group_sub_links_tsv` | `panel_v313` |
| New | `POST /panel/api/clients/retireReplica` | `client.go` | `retire_replica` | `panel_v313` |
| New | `POST /panel/api/clients/subLinks/lookup` | `client.go` | `lookup_sub_links` | `live` |
| New | `GET /panel/api/clients/unattachedAudit` | `client.go` | `unattached_audit` | `live` |
| New | `GET /panel/api/clients/userSuggestions` | `client.go` | `user_suggestions` | `live` |
| New | `POST /panel/api/inboundMovePeer/apply` | `inbound_move_peer.go` | `apply` | `panel_v313` |
| New | `POST /panel/api/inboundMovePeer/enroll` | `inbound_move_peer.go` | `enroll` | `panel_v313` |
| New | `GET /panel/api/inboundMovePeer/identity` | `inbound_move_peer.go` | `identity` | `panel_v313` |
| New | `POST /panel/api/inboundMovePeer/preflight` | `inbound_move_peer.go` | `preflight` | `panel_v313` |
| New | `POST /panel/api/inboundMovePeer/recoveryStatus` | `inbound_move_peer.go` | `recovery_status` | `panel_v313` |
| New | `POST /panel/api/inboundMovePeer/reserve` | `inbound_move_peer.go` | `reserve` | `panel_v313` |
| New | `POST /panel/api/inboundMovePeer/status` | `inbound_move_peer.go` | `status` | `panel_v313` |
| New | `GET /panel/api/inbounds/catalog` | `inbound.go` | `catalog` | `live` |
| New | `POST /panel/api/inbounds/checkTag` | `inbound.go` | `check_tag` | `panel_v313` |
| New | `POST /panel/api/inbounds/move/enroll/{id}` | `inbound_move.go` | `enroll_move` | `panel_v313` |
| New | `POST /panel/api/inbounds/move/operation/{operation}/cancel` | `inbound_move.go` | `cancel_move` | `panel_v313` |
| New | `POST /panel/api/inbounds/move/operation/{operation}/recover` | `inbound_move.go` | `recover_move` | `panel_v313` |
| New | `POST /panel/api/inbounds/move/operation/{operation}/start` | `inbound_move.go` | `start_move` | `panel_v313` |
| New | `POST /panel/api/inbounds/move/{id}/preview` | `inbound_move.go` | `preview_move` | `panel_v313` |
| New | `POST /panel/api/inbounds/move/{id}/reserve` | `inbound_move.go` | `reserve_move` | `panel_v313` |
| New | `GET /panel/api/inbounds/move/{id}/status` | `inbound_move.go` | `move_status` | `panel_v313` |
| New | `GET /panel/api/inbounds/summary` | `inbound.go` | `summary` | `live` |
| New | `GET /panel/api/inbounds/{id}/clients` | `inbound.go` | `clients` | `panel_v313` |
| New | `POST /panel/api/inbounds/{id}/guardedRemark` | `inbound.go` | `guarded_remark` | `panel_v313` |
| New | `GET /panel/api/inbounds/{id}/info` | `inbound_info.go` | `info` | `live` |
| New | `GET /panel/api/inbounds/{id}/mixedLinks` | `inbound.go` | `mixed_links` | `panel_v313` |
| New | `GET /panel/api/inbounds/{id}/peerExport` | `inbound_info.go` | `peer_export` | `panel_v313` |
| New | `GET /panel/api/mcp` | `api.go` | `probe_get` | `panel_v313` |
| New | `GET /panel/api/nodes/overview` | `node.go` | `overview` | `live` |
| New | `POST /panel/api/nodes/routing` | `node.go` | `set_routing` | `panel_v313` |
| New | `GET /panel/api/nodes/routing` | `node.go` | `routing` | `panel_v313` |
| New | `POST /panel/api/server/dropDepletedSessions` | `server.go` | `drop_depleted_sessions` | `panel_v313` |
| New | `GET /panel/api/xray/masterRouting` | `xray_setting.go` | `master_routing` | `live` |
| New | `POST /panel/api/xray/masterRouting` | `xray_setting.go` | `apply_master_routing` | `panel_v313` |
| New | `POST /panel/api/xray/masterRouting/remove` | `xray_setting.go` | `remove_master_routing` | `panel_v313` |
| New | `POST /panel/api/xray/openvpnPreflight` | `xray_setting.go` | `openvpn_preflight` | `panel_v313` |
| New | `GET /panel/api/xray/openvpnStatus` | `xray_setting.go` | `openvpn_status` | `live` |
| New | `POST /panel/api/xray/parseOutboundLink` | `xray_setting.go` | `parse_outbound_link` | `panel_v313` |
| New | `POST /panel/api/xray/reconnectOpenVPN` | `xray_setting.go` | `reconnect_openvpn` | `panel_v313` |
| Revised | `GET /csrf-token` | `.go` | `csrf_token` | `live` |
| Revised | `POST /panel/api/clients/activeInbounds` | `client.go` | `active_inbounds_by_guid` | `clients` |
| Revised | `POST /panel/api/clients/add` | `client.go` | `create_detailed` | `panel_v313` |
| Revised | `POST /panel/api/clients/bulkAdjust` | `client.go` | `bulk_adjust_detailed`, `adjust_group` | `panel_v313` |
| Revised | `POST /panel/api/clients/bulkAttach` | `client.go` | `bulk_attach_detailed` | `clients` |
| Revised | `POST /panel/api/clients/bulkCreate` | `client.go` | `bulk_create_detailed` | `clients` |
| Revised | `POST /panel/api/clients/bulkDel` | `client.go` | `bulk_delete_detailed`, `delete_group_members` | `clients` |
| Revised | `POST /panel/api/clients/bulkDetach` | `client.go` | `start_bulk_detach` | `panel_v313` |
| Revised | `POST /panel/api/clients/bulkDisable` | `client.go` | `bulk_disable_detailed` | `clients` |
| Revised | `POST /panel/api/clients/bulkEnable` | `client.go` | `bulk_enable_detailed` | `clients` |
| Revised | `POST /panel/api/clients/del` | `client.go` | `delete_detailed` | `panel_v313` |
| Revised | `POST /panel/api/clients/del/{email}` | `client.go` | `delete_with_policy` | `clients` |
| Revised | `GET /panel/api/clients/get` | `client.go` | `delete_binding` | `panel_v313` |
| Revised | `POST /panel/api/clients/groups/bulkAdd` | `group.go` | `group_bulk_add` | `panel_v313` |
| Revised | `POST /panel/api/clients/groups/bulkRemove` | `group.go` | `group_bulk_remove` | `panel_v313` |
| Revised | `POST /panel/api/clients/onlinesByGuid` | `client.go` | `onlines_by_guid` | `clients` |
| Revised | `POST /panel/api/clients/update` | `client.go` | `update_detailed` | `clients` |
| Revised | `POST /panel/api/clients/update/{email}` | `client.go` | `patch_detailed` | `clients` |
| Revised | `POST /panel/api/clients/{email}/attach` | `client.go` | `attach_detailed` | `panel_v313` |
| Revised | `POST /panel/api/clients/{email}/detach` | `client.go` | `detach_detailed` | `panel_v313` |
| Revised | `GET /panel/api/inbounds/allLinks` | `inbound.go` | `links_for` | `live` |
| Revised | `GET /panel/api/inbounds/options` | `inbound.go` | `options_detailed` | `inbounds` |
| Revised | `GET /panel/api/inbounds/trafficSnapshot` | `inbound.go` | `traffic_snapshot_parts` | `live` |
| Revised | `POST /panel/api/inbounds/update/{id}` | `inbound.go` | `update_clearing_fallbacks` | `inbounds` |
| Revised | `POST /panel/api/mcp` | `api.go` | `call_tool` | `live` |
| Revised | `POST /panel/api/nodes/add` | `node.go` | `create` | `nodes` |
| Revised | `GET /panel/api/nodes/get/{id}` | `node.go` | `get_detailed` | `panel_v313` |
| Revised | `GET /panel/api/nodes/history/{id}/{metric}/{bucket}` | `node.go` | `history` | `nodes` |
| Revised | `GET /panel/api/nodes/list` | `node.go` | `list_detailed` | `panel_v313` |
| Revised | `POST /panel/api/server/getRemoteCertHash` | `server.go` | `remote_certificate_hashes_with_sni` | `server` |
| Revised | `GET /panel/api/server/status` | `server.go` | `sample` | `live` |
| Revised | `POST /panel/api/setting/apiTokens/create` | `setting.go` | `create_api_token` | `live` |
| Revised | `GET /panel/api/sub-balancers` | `sub_balancer.go` | `list_detailed` | `live` |
| Revised | `POST /panel/api/sub-balancers` | `sub_balancer.go` | `create_with_observatory` | `upstream_v313` |
| Revised | `POST /panel/api/sub-balancers/{id}` | `sub_balancer.go` | `update_with_observatory` | `upstream_v313` |
| Revised | `DELETE /panel/api/sub-balancers/{id}` | `sub_balancer.go` | `delete` | `upstream_v313` |
| Revised | `POST /panel/api/sub-balancers/{id}/del` | `sub_balancer.go` | `delete_via_post` | `upstream_v313` |
| Revised | `POST /panel/api/xray/pia/{action}` | `xray_setting.go` | `register_pia_with_renewal` | `settings` |
| Revised | `GET /sponsors` | `.go` | `sponsors` | `controllers_v313` |
| Revised | `GET /ws` | `.go` | `connect` | `live` |
| Reference | `GET /panel/api/clients/list/paged` | `client.go` | `list_paged` | `clients` |
| Reference | `GET /panel/api/clients/bulkAttach/{id}` | `client_attach_jobs.go` | `bulk_attach_status` | `clients` |
| Reference | `GET /panel/api/inbounds/list` | `inbound.go` | `list` | `live` |
