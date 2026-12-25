use std::collections::HashSet;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use reqwest::Method;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::models::{
    ActiveInboundsByGuid, AffectedCount, BulkAdjustRequest, BulkAdjustResult, BulkAttachResult,
    BulkCreateResult, BulkDeleteResult, BulkDetachResult, BulkSetEnabledResult, ClientConfig,
    ClientCreateRequest, ClientDetails, ClientExternalLinkInput, ClientHwidDevice, ClientIpInfo,
    ClientIpsByGuid, ClientMutationStatus, ClientPage, ClientPageRequest, ClientWithAttachments,
    ClientsByGuid, DeletedCount, GroupName, GroupSummary, LastOnlineByEmail, TrafficPolicy,
};
use super::operations::{
    AttachCandidatePage, AttachCandidateRequest, AttachJob, AttachJobStatus, AttachSelection,
    ClientRenewalPreview, ClientRenewalPreviewRequest, ClientUsageHistory, KeepAlive,
    WireGuardDevicePatch, WireGuardDevices,
};
use crate::{
    Client, ClientTraffic, Error, Result,
    client::{AuthenticationScope, Rejection},
    response::ApiResponse,
};

const ROOT: &str = "panel/api/clients";

/// Client and client-group endpoints for a [`Client`].
#[derive(Clone, Copy, Debug)]
pub struct ClientsApi<'client> {
    client: &'client Client,
    rejection: Rejection,
}

impl<'client> ClientsApi<'client> {
    pub(crate) const fn new(client: &'client Client) -> Self {
        Self {
            client,
            rejection: Rejection::ClientWrite,
        }
    }

    // Local-result adapters must preserve Error::Api for existing match arms.
    // The policy is copied for this call only and never stored on the shared client.
    fn standard_errors(self) -> Self {
        Self {
            rejection: Rejection::Standard,
            ..self
        }
    }

    /// Lists all clients with full records, attachments, and traffic.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or response contract fails.
    pub async fn list(self) -> Result<Vec<ClientWithAttachments>> {
        self.get_object("list").await
    }

    /// Lists one filtered page with stable global summary counters.
    ///
    /// # Errors
    ///
    /// Returns an error when query encoding, transport, or decoding fails.
    pub async fn list_paged(self, request: &ClientPageRequest) -> Result<ClientPage> {
        let query = PageQuery::from(request);
        let path = format!("{ROOT}/list/paged");
        let envelope = self
            .client
            .execute_query::<ClientPage, _>(
                Method::GET,
                &path,
                &query,
                AuthenticationScope::PanelApi,
            )
            .await?;
        self.required_object(Method::GET, &path, envelope)
    }

    /// Fetches a client by its unique email/name.
    ///
    /// # Errors
    ///
    /// Returns an error when the client cannot be fetched or decoded.
    pub async fn get(self, email: &str) -> Result<ClientDetails> {
        if matches!(email, "." | "..") {
            return self.get_by_email_query(email).await;
        }
        self.get_object(&format!("get/{}", segment(email))).await
    }

    /// Fetches a client using the query alias, including names with dot segments.
    ///
    /// # Errors
    /// Returns an error when the client cannot be fetched or decoded.
    pub async fn get_by_email_query(self, email: &str) -> Result<ClientDetails> {
        self.query_object(Method::GET, "get", &[("email", email)])
            .await
    }

    /// Fetches all clients with the specified subscription identifier.
    ///
    /// # Errors
    /// Returns an error for the unsupported IDs `.` and `..`, or when lookup or decoding fails.
    pub async fn get_by_subscription_id(self, sub_id: &str) -> Result<Vec<ClientDetails>> {
        require_path_identifier(sub_id, "subscription lookup")?;
        self.get_object(&format!("get/subId/{}", segment(sub_id)))
            .await
    }

    /// Fetches traffic windows and recent settings changes for one client.
    ///
    /// # Errors
    /// Returns an error for the unsupported names `.` and `..`, or when fetching history fails.
    pub async fn usage_history(self, email: &str) -> Result<ClientUsageHistory> {
        require_path_identifier(email, "usage history")?;
        self.get_object(&format!("usageHistory/{}", segment(email)))
            .await
    }

    /// Previews the panel's renewal schedule for supplied client settings.
    ///
    /// # Errors
    /// Returns an error when the schedule is invalid or cannot be decoded.
    pub async fn renewal_preview(
        self,
        request: &ClientRenewalPreviewRequest,
    ) -> Result<ClientRenewalPreview> {
        self.post_object("renewalPreview", Some(request)).await
    }

    /// Lists clients eligible for bulk attachment, optionally freezing the matching scope.
    ///
    /// # Errors
    /// Returns an error when the requested inbound scope or response is invalid.
    pub async fn attach_candidates(
        self,
        request: &AttachCandidateRequest,
    ) -> Result<AttachCandidatePage> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Query<'a> {
            source_id: Option<i64>,
            inbound_ids: String,
            page: Option<u32>,
            search: &'a str,
            group: &'a str,
            freeze: bool,
            scope_search: &'a str,
            scope_group: &'a str,
        }

        self.query_object(
            Method::GET,
            "attachCandidates",
            &Query {
                source_id: request.source_id,
                inbound_ids: join_numbers(&request.inbound_ids),
                page: request.page,
                search: &request.search,
                group: &request.group,
                freeze: request.freeze,
                scope_search: &request.scope_search,
                scope_group: &request.scope_group,
            },
        )
        .await
    }

    /// Schedules bulk attachment using IDs or a frozen selection.
    ///
    /// A stale frozen selection may return a job ID before validation. Poll
    /// [`Self::bulk_attach_status`] and inspect [`AttachJobStatus::error`] when the job finishes.
    ///
    /// # Errors
    /// Returns an error for synchronous failures, such as another job already running.
    pub async fn start_bulk_attach(
        self,
        inbound_ids: &[i64],
        selection: &AttachSelection,
    ) -> Result<AttachJob> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            inbound_ids: &'a [i64],
            selection: &'a AttachSelection,
        }

        self.post_object(
            "bulkAttach",
            Some(&Body {
                inbound_ids,
                selection,
            }),
        )
        .await
    }

    /// Polls a scheduled attachment job.
    ///
    /// # Errors
    /// Returns an error when the job has expired or cannot be fetched.
    pub async fn bulk_attach_status(self, job_id: &str) -> Result<AttachJobStatus> {
        self.get_object(&format!("bulkAttach/{}", segment(job_id)))
            .await
    }

    /// Returns this client's `WireGuard` devices grouped by inbound.
    ///
    /// # Errors
    /// Returns an error when the client or response cannot be fetched.
    pub async fn wireguard_devices(self, email: &str) -> Result<WireGuardDevices> {
        self.query_object(Method::GET, "wireguardDevices", &[("email", email)])
            .await
    }

    /// Creates an additional `WireGuard` peer and returns the current device state.
    ///
    /// # Errors
    /// Returns an error when the device cannot be created or the limit has been reached.
    pub async fn add_wireguard_device(self, email: &str, name: &str) -> Result<WireGuardDevices> {
        #[derive(Serialize)]
        struct Body<'a> {
            name: &'a str,
        }
        self.query_json_object(
            Method::POST,
            "wireguardDevices",
            &[("email", email)],
            &Body { name },
        )
        .await
    }

    /// Updates a `WireGuard` device and returns the current device state.
    ///
    /// # Errors
    /// Returns an error when validation or the update fails.
    pub async fn update_wireguard_device(
        self,
        email: &str,
        id: &str,
        patch: &WireGuardDevicePatch,
    ) -> Result<WireGuardDevices> {
        self.query_json_object(
            Method::PATCH,
            &format!("wireguardDevices/{}", segment(id)),
            &[("email", email)],
            patch,
        )
        .await
    }

    /// Deletes an additional `WireGuard` device and returns the remaining devices.
    ///
    /// # Errors
    /// Returns an error when the device is missing or cannot be removed.
    pub async fn delete_wireguard_device(self, email: &str, id: &str) -> Result<WireGuardDevices> {
        self.query_object(
            Method::DELETE,
            &format!("wireguardDevices/{}", segment(id)),
            &[("email", email)],
        )
        .await
    }

    /// Changes the allowed number of `WireGuard` peers for a client.
    ///
    /// # Errors
    /// Returns an error when the limit is invalid or cannot be applied.
    pub async fn set_wireguard_device_limit(
        self,
        email: &str,
        limit: u32,
    ) -> Result<WireGuardDevices> {
        #[derive(Serialize)]
        struct Body {
            limit: u32,
        }
        self.query_json_object(
            Method::PUT,
            "wireguardDevices/limit",
            &[("email", email)],
            &Body { limit },
        )
        .await
    }

    /// Fetches all clients associated with a positive Telegram user ID.
    ///
    /// # Errors
    ///
    /// Returns an error when the lookup or response decoding fails.
    pub async fn get_by_telegram_id(self, telegram_id: i64) -> Result<Vec<ClientDetails>> {
        self.get_object(&format!("get/tgId/{telegram_id}")).await
    }

    /// Returns one client's shared traffic row.
    ///
    /// # Errors
    ///
    /// Returns an error when traffic cannot be fetched or decoded.
    pub async fn traffic(self, email: &str) -> Result<ClientTraffic> {
        self.get_object(&format!("traffic/{}", segment(email)))
            .await
    }

    /// Returns all share links for a subscription identifier.
    ///
    /// # Errors
    ///
    /// Returns an error when link generation or decoding fails.
    pub async fn subscription_links(self, sub_id: &str) -> Result<Vec<String>> {
        self.get_object(&format!("subLinks/{}", segment(sub_id)))
            .await
    }

    /// Returns all share links for one client across attached inbounds.
    ///
    /// # Errors
    ///
    /// Returns an error when link generation or decoding fails.
    pub async fn links(self, email: &str) -> Result<Vec<String>> {
        self.get_object(&format!("links/{}", segment(email))).await
    }

    /// Lists devices registered against a client's subscription identifier.
    ///
    /// 3x-ui stores only a hash of the raw HWID; this response contains
    /// non-secret metadata and the revocation identifier.
    ///
    /// # Errors
    ///
    /// Returns an error when the request or response contract fails.
    pub async fn hwid_devices(self, email: &str) -> Result<Vec<ClientHwidDevice>> {
        self.post_object(&format!("hwids/{}", segment(email)), None::<&()>)
            .await
    }

    /// Blocks or unblocks a registered subscription device without removing it.
    ///
    /// # Errors
    /// Returns an error for the unsupported names `.` and `..`, or when the update fails.
    pub async fn set_hwid_blocked(self, email: &str, id: i64, blocked: bool) -> Result<()> {
        #[derive(Serialize)]
        struct Body {
            blocked: bool,
        }
        require_path_identifier(email, "HWID blocking")?;
        self.post_empty(
            &format!("hwids/{}/{id}/block", segment(email)),
            Some(&Body { blocked }),
        )
        .await
    }

    /// Clears every registered HWID device for a client.
    ///
    /// # Errors
    ///
    /// Returns an error when the panel cannot clear the registrations.
    pub async fn clear_hwid_devices(self, email: &str) -> Result<()> {
        let suffix = format!("hwids/{}", segment(email));
        let path = format!("{ROOT}/{suffix}");
        self.client
            .execute::<Value, ()>(Method::DELETE, &path, None, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }

    /// Revokes one registered HWID device by its database identifier.
    ///
    /// # Errors
    ///
    /// Returns an error when the device does not exist or cannot be revoked.
    pub async fn delete_hwid_device(self, email: &str, id: i64) -> Result<()> {
        let suffix = format!("hwids/{}/{}", segment(email), id);
        let path = format!("{ROOT}/{suffix}");
        self.client
            .execute::<Value, ()>(Method::DELETE, &path, None, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }

    /// Creates a client and attaches it to the selected inbounds.
    ///
    /// The panel can commit a subset of attachments before returning an
    /// error. If the reply is lost or the write fails, use [`Self::get`]
    /// with read access to compare [`ClientDetails::inbound_ids`] with the
    /// requested IDs. A match describes current state, not who wrote it.
    /// Avoid blind retries and rollback. On success, `node_pending` means
    /// node synchronization is still outstanding.
    ///
    /// # Errors
    ///
    /// Returns an error on validation, transport, panel or decoding failure.
    /// A timeout does not establish whether the panel committed changes.
    pub async fn create(self, request: &ClientCreateRequest) -> Result<ClientMutationStatus> {
        validate_keep_alive_for_write(request.client.keep_alive)?;
        self.post_status("add", request).await
    }

    /// Updates a client with the fields serialized from its full configuration.
    ///
    /// For individual field changes, use [`Self::patch`].
    /// Updates to a legacy client named `.` or `..` require a valid replacement email.
    ///
    /// # Errors
    /// Returns an error when validation, transport, or decoding fails.
    pub async fn update(self, email: &str, client: &ClientConfig) -> Result<ClientMutationStatus> {
        self.update_on_inbounds(email, client, &[]).await
    }

    /// Applies changes to only the supplied fields.
    /// A patch for a legacy client named `.` or `..` must include a valid replacement email.
    ///
    /// # Errors
    /// Returns an error when validation, transport, or decoding fails.
    pub async fn patch(
        self,
        email: &str,
        patch: &super::ClientPatch,
    ) -> Result<ClientMutationStatus> {
        self.patch_on_inbounds(email, patch, &[]).await
    }

    /// Restricts per-inbound configuration changes to selected attachments.
    ///
    /// Canonical client fields such as group and enabled state remain global.
    /// An empty slice applies the update to all attachments.
    ///
    /// # Errors
    /// Returns an error when validation, transport, or decoding fails.
    pub async fn update_on_inbounds(
        self,
        email: &str,
        client: &ClientConfig,
        inbound_ids: &[i64],
    ) -> Result<ClientMutationStatus> {
        validate_keep_alive_for_write(client.keep_alive)?;
        self.write_client_update(email, client, inbound_ids).await
    }

    /// Applies a partial update to the specified attachments.
    ///
    /// Canonical fields remain global. An empty slice applies to all attachments.
    ///
    /// # Errors
    /// Returns an error when validation, transport, or decoding fails.
    pub async fn patch_on_inbounds(
        self,
        email: &str,
        patch: &super::ClientPatch,
        inbound_ids: &[i64],
    ) -> Result<ClientMutationStatus> {
        validate_keep_alive_for_write(patch.keep_alive)?;
        self.write_client_update(email, patch, inbound_ids).await
    }

    async fn write_client_update(
        self,
        email: &str,
        body: &impl Serialize,
        inbound_ids: &[i64],
    ) -> Result<ClientMutationStatus> {
        Ok(self
            .standard_errors()
            .update_report(email, body, inbound_ids)
            .await?
            .unwrap_or_default())
    }

    async fn update_report<T: DeserializeOwned>(
        self,
        email: &str,
        body: &impl Serialize,
        inbound_ids: &[i64],
    ) -> Result<Option<T>> {
        let mut query = Vec::new();
        let suffix = if matches!(email, "." | "..") {
            query.push(("email", email.to_owned()));
            "update".to_owned()
        } else {
            format!("update/{}", segment(email))
        };
        if !inbound_ids.is_empty() {
            query.push(("inboundIds", join_numbers(inbound_ids)));
        }
        let path = format!("{ROOT}/{suffix}");
        let envelope = self
            .client
            .execute_json(
                Method::POST,
                &path,
                Some(body),
                AuthenticationScope::PanelApi,
                self.rejection,
                |request| request.query(&query),
            )
            .await?;
        Ok(envelope.obj)
    }

    /// Deletes a client from every inbound.
    ///
    /// Set `keep_traffic` to retain its traffic row for a future recreation.
    ///
    /// # Errors
    /// Returns an error when the panel cannot complete the deletion.
    pub async fn delete(self, email: &str, keep_traffic: bool) -> Result<()> {
        let policy = if keep_traffic {
            TrafficPolicy::Keep
        } else {
            TrafficPolicy::Delete
        };
        self.delete_with_policy(email, policy).await
    }

    /// Deletes a client from every inbound with an explicit traffic policy.
    ///
    /// ```no_run
    /// use xui_rs::{Client, TrafficPolicy};
    ///
    /// # async fn remove(client: &Client, email: &str) -> xui_rs::Result<()> {
    /// client.clients().delete_with_policy(email, TrafficPolicy::Keep).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns an error when the panel cannot complete the deletion.
    pub async fn delete_with_policy(self, email: &str, policy: TrafficPolicy) -> Result<()> {
        let keep = match policy {
            TrafficPolicy::Keep => "1",
            TrafficPolicy::Delete => "0",
        };
        let mut query = vec![("keepTraffic", keep)];
        let path = if matches!(email, "." | "..") {
            query.push(("email", email));
            format!("{ROOT}/del")
        } else {
            format!("{ROOT}/del/{}", segment(email))
        };
        self.client
            .execute_query::<Value, _>(Method::POST, &path, &query, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }

    /// Attaches an existing client to additional inbounds.
    ///
    /// # Errors
    ///
    /// Returns an error when validation or attachment fails.
    pub async fn attach(self, email: &str, inbound_ids: &[i64]) -> Result<ClientMutationStatus> {
        self.post_status(
            &format!("{}/attach", segment(email)),
            &InboundIdsBody { inbound_ids },
        )
        .await
    }

    /// Detaches a client from selected inbounds without deleting its record.
    ///
    /// # Errors
    ///
    /// Returns an error when validation or detachment fails.
    pub async fn detach(self, email: &str, inbound_ids: &[i64]) -> Result<ClientMutationStatus> {
        self.post_status(
            &format!("{}/detach", segment(email)),
            &InboundIdsBody { inbound_ids },
        )
        .await
    }

    /// Replaces all external links and remote subscriptions for a client.
    /// Use [`super::ClientExternalLink::to_input`] to retain controls on existing rows.
    ///
    /// # Errors
    ///
    /// Returns an error when a link is invalid or replacement fails.
    pub async fn set_external_links(
        self,
        email: &str,
        external_links: &[ClientExternalLinkInput],
    ) -> Result<()> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            external_links: &'a [ClientExternalLinkInput],
        }

        self.post_empty(
            &format!("{}/externalLinks", segment(email)),
            Some(&Body { external_links }),
        )
        .await
    }

    /// Exports every client in the portable create/import shape.
    ///
    /// # Errors
    ///
    /// Returns an error when export or response decoding fails.
    pub async fn export(self) -> Result<Vec<ClientCreateRequest>> {
        self.get_object("export").await
    }

    /// Imports portable client payloads without overwriting existing emails.
    /// Omit legacy keepalive values or replace them with supported intervals before importing.
    ///
    /// # Errors
    ///
    /// Returns an error when nested JSON encoding, validation, or transport fails.
    pub async fn import(self, clients: &[ClientCreateRequest]) -> Result<BulkCreateResult> {
        #[derive(Serialize)]
        struct Body {
            data: String,
        }

        clients
            .iter()
            .try_for_each(|request| validate_keep_alive_for_write(request.client.keep_alive))?;
        let data = serde_json::to_string(clients).map_err(|source| Error::Encode {
            operation: "import clients",
            source,
        })?;
        self.post_object("import", Some(&Body { data })).await
    }

    /// Deletes all unattached client records.
    ///
    /// # Errors
    ///
    /// Returns an error when cleanup or decoding fails.
    pub async fn delete_orphans(self) -> Result<DeletedCount> {
        self.post_object::<DeletedCount, ()>("delOrphans", None)
            .await
    }

    /// Resets traffic for every client.
    ///
    /// # Errors
    ///
    /// Returns an error when the reset fails.
    pub async fn reset_all_traffic(self) -> Result<()> {
        self.post_empty::<()>("resetAllTraffics", None).await
    }

    /// Deletes all expired or quota-depleted clients.
    ///
    /// # Errors
    ///
    /// Returns an error when cleanup or decoding fails.
    pub async fn delete_depleted(self) -> Result<DeletedCount> {
        self.post_object::<DeletedCount, ()>("delDepleted", None)
            .await
    }

    /// Applies a signed expiry/quota change and optional typed flow directive.
    ///
    /// The panel deduplicates emails within a request, but separate calls can
    /// apply the same expiry/quota delta again. Inspect both result fields:
    /// a skipped field does not imply that every change for that client failed.
    /// After an ambiguous response, reconcile client and attachment state before
    /// retrying. Cookie-authenticated calls may be replayed once after HTTP 403.
    ///
    /// # Errors
    ///
    /// Returns an error when adjustment or decoding fails. Earlier server-side
    /// changes may already have committed. Panel rejections retain [`Error::Api`].
    /// Use [`Self::bulk_adjust_detailed`] for partial progress on rejection.
    pub async fn bulk_adjust(self, request: &BulkAdjustRequest) -> Result<BulkAdjustResult> {
        let api = self.standard_errors();
        Ok(api.bulk_adjust_detailed(request).await?.local)
    }

    /// Appends external links to multiple clients through the bulk-adjust endpoint.
    ///
    /// # Errors
    /// Returns an error when the link set is invalid or the append fails.
    pub async fn bulk_append_external_links(
        self,
        emails: &[impl AsRef<str>],
        external_links: &[ClientExternalLinkInput],
    ) -> Result<BulkAdjustResult> {
        Ok(self
            .standard_errors()
            .bulk_append_external_links_detailed(emails, external_links)
            .await?
            .local)
    }

    /// Generates a local Happ Crypt5 link for a client database identifier.
    ///
    /// # Errors
    ///
    /// Returns an error if Happ links are disabled, the client is missing, or transport fails.
    pub async fn happ_link(self, client_id: i64) -> Result<super::HappLink> {
        self.post_object(&format!("happLink/{client_id}"), None::<&()>)
            .await
    }

    /// Enables multiple clients.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation or decoding fails.
    pub async fn bulk_enable(self, emails: &[impl AsRef<str>]) -> Result<BulkSetEnabledResult> {
        let api = self.standard_errors();
        Ok(api.bulk_enable_detailed(emails).await?.local)
    }

    /// Disables multiple clients.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation or decoding fails.
    pub async fn bulk_disable(self, emails: &[impl AsRef<str>]) -> Result<BulkSetEnabledResult> {
        let api = self.standard_errors();
        Ok(api.bulk_disable_detailed(emails).await?.local)
    }

    /// Deletes multiple clients.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation or decoding fails.
    pub async fn bulk_delete(
        self,
        emails: &[impl AsRef<str>],
        keep_traffic: bool,
    ) -> Result<BulkDeleteResult> {
        let api = self.standard_errors();
        Ok(api.bulk_delete_detailed(emails, keep_traffic).await?.local)
    }

    /// Creates multiple clients and reports per-item skips.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation or decoding fails.
    pub async fn bulk_create(self, clients: &[ClientCreateRequest]) -> Result<BulkCreateResult> {
        let api = self.standard_errors();
        Ok(api.bulk_create_detailed(clients).await?.local)
    }

    /// Attaches multiple clients to multiple inbounds.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation or decoding fails.
    pub async fn bulk_attach(
        self,
        emails: &[impl AsRef<str>],
        inbound_ids: &[i64],
    ) -> Result<BulkAttachResult> {
        let api = self.standard_errors();
        Ok(api.bulk_attach_detailed(emails, inbound_ids).await?.local)
    }

    /// Detaches multiple clients from multiple inbounds.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk operation or decoding fails.
    pub async fn bulk_detach(
        self,
        emails: &[impl AsRef<str>],
        inbound_ids: &[i64],
    ) -> Result<BulkDetachResult> {
        let api = self.standard_errors();
        Ok(api.bulk_detach_detailed(emails, inbound_ids).await?.local)
    }

    /// Resets traffic for multiple clients and returns the affected count.
    ///
    /// # Errors
    ///
    /// Returns an error when the bulk reset or decoding fails.
    pub async fn bulk_reset_traffic(self, emails: &[impl AsRef<str>]) -> Result<AffectedCount> {
        let emails = owned_strings(emails);
        self.post_object("bulkResetTraffic", Some(&EmailsBody { emails: &emails }))
            .await
    }

    /// Resets traffic for one client and re-enables it on attached inbounds.
    ///
    /// # Errors
    ///
    /// Returns an error when the reset fails.
    pub async fn reset_traffic(self, email: &str) -> Result<()> {
        self.post_empty::<()>(&format!("resetTraffic/{}", segment(email)), None)
            .await
    }

    /// Replaces one client's upload and download counters.
    ///
    /// # Errors
    ///
    /// Returns an error when the update fails.
    pub async fn update_traffic(self, email: &str, upload: i64, download: i64) -> Result<()> {
        #[derive(Serialize)]
        struct Body {
            upload: i64,
            download: i64,
        }

        self.post_empty(
            &format!("updateTraffic/{}", segment(email)),
            Some(&Body { upload, download }),
        )
        .await
    }

    /// Lists display-ready source IP observations for one client.
    ///
    /// # Errors
    ///
    /// Returns an error when lookup or decoding fails.
    pub async fn ips(self, email: &str) -> Result<Vec<ClientIpInfo>> {
        self.post_object::<Vec<ClientIpInfo>, ()>(&format!("ips/{}", segment(email)), None)
            .await
    }

    /// Clears one client's recorded source IPs.
    ///
    /// # Errors
    ///
    /// Returns an error when cleanup fails.
    pub async fn clear_ips(self, email: &str) -> Result<()> {
        self.post_empty::<()>(&format!("clearIps/{}", segment(email)), None)
            .await
    }

    /// Lists emails currently online across the panel tree.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or decoding fails.
    pub async fn onlines(self) -> Result<Vec<String>> {
        self.post_object::<Vec<String>, ()>("onlines", None).await
    }

    /// Lists online emails grouped by stable panel GUID.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or decoding fails.
    pub async fn onlines_by_guid(self) -> Result<ClientsByGuid> {
        self.post_object::<ClientsByGuid, ()>("onlinesByGuid", None)
            .await
    }

    /// Returns source-IP observations grouped by panel GUID and email.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or decoding fails.
    pub async fn client_ips_by_guid(self) -> Result<ClientIpsByGuid> {
        self.post_object::<ClientIpsByGuid, ()>("clientIpsByGuid", None)
            .await
    }

    /// Returns recently active inbound tags grouped by panel GUID.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or decoding fails.
    pub async fn active_inbounds_by_guid(self) -> Result<ActiveInboundsByGuid> {
        self.post_object::<crate::response::ActivityReports, ()>("activeInbounds", None)
            .await
            .map(crate::response::ActivityReports::observed)
    }

    /// Returns last-online timestamps keyed by client email.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or decoding fails.
    pub async fn last_online(self) -> Result<LastOnlineByEmail> {
        self.post_object::<LastOnlineByEmail, ()>("lastOnline", None)
            .await
    }

    /// Lists all client groups with counts and traffic since group reset.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or decoding fails.
    pub async fn groups(self) -> Result<Vec<GroupSummary>> {
        self.get_object("groups").await
    }

    /// Lists emails belonging to one group.
    ///
    /// # Errors
    ///
    /// Returns an error when retrieval or decoding fails.
    pub async fn group_emails(self, name: &str) -> Result<Vec<String>> {
        self.get_object(&format!("groups/{}/emails", segment(name)))
            .await
    }

    /// Creates an empty group placeholder.
    ///
    /// # Errors
    /// Returns an error when validation, creation, or decoding fails.
    pub async fn create_group(self, name: &str) -> Result<GroupName> {
        self.create_group_with_hosts(name, &[] as &[String]).await
    }

    /// Creates a group with subscription host group bindings.
    ///
    /// # Errors
    /// Returns an error when validation, creation, or decoding fails.
    pub async fn create_group_with_hosts(
        self,
        name: &str,
        host_group_ids: &[impl AsRef<str>],
    ) -> Result<GroupName> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            name: &'a str,
            #[serde(skip_serializing_if = "Vec::is_empty")]
            host_group_ids: Vec<String>,
        }
        self.post_object(
            "groups/create",
            Some(&Body {
                name,
                host_group_ids: owned_strings(host_group_ids),
            }),
        )
        .await
    }

    /// Renames a group and its memberships while preserving host group bindings.
    ///
    /// # Errors
    /// Returns an error when validation, rename, or decoding fails.
    pub async fn rename_group(self, old_name: &str, new_name: &str) -> Result<AffectedCount> {
        self.rename_group_with_hosts(old_name, new_name, None).await
    }

    /// Renames a group and optionally replaces its host group bindings.
    ///
    /// Pass an empty list to clear the bindings.
    ///
    /// # Errors
    /// Returns an error when validation, rename, or decoding fails.
    pub async fn rename_group_with_hosts(
        self,
        old_name: &str,
        new_name: &str,
        host_group_ids: Option<&[String]>,
    ) -> Result<AffectedCount> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            old_name: &'a str,
            new_name: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            host_group_ids: Option<&'a [String]>,
        }
        self.post_object(
            "groups/rename",
            Some(&Body {
                old_name,
                new_name,
                host_group_ids,
            }),
        )
        .await
    }

    /// Replaces a group's host bindings and returns the normalized list.
    ///
    /// # Errors
    /// Returns an error when the group or a host group is invalid.
    pub async fn set_group_hosts(
        self,
        name: &str,
        host_group_ids: &[impl AsRef<str>],
    ) -> Result<Vec<String>> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body {
            host_group_ids: Vec<String>,
        }
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct UpdatedHosts {
            #[serde(deserialize_with = "crate::response::null_default")]
            host_group_ids: Vec<String>,
        }
        if matches!(name, "." | "..") {
            // The body-based controller delegates to the same group-host service,
            // but returns only the affected count. Match that service's normalization.
            let mut seen = HashSet::new();
            let normalized = host_group_ids
                .iter()
                .map(|id| id.as_ref().trim())
                .filter(|id| !id.is_empty() && seen.insert(*id))
                .map(str::to_owned)
                .collect::<Vec<_>>();
            self.rename_group_with_hosts(name, name, Some(&normalized))
                .await?;
            return Ok(normalized);
        }
        let result: UpdatedHosts = self
            .post_object(
                &format!("groups/{}/hosts", segment(name)),
                Some(&Body {
                    host_group_ids: owned_strings(host_group_ids),
                }),
            )
            .await?;
        Ok(result.host_group_ids)
    }

    /// Deletes a group while retaining its clients.
    ///
    /// # Errors
    ///
    /// Returns an error when deletion or decoding fails.
    pub async fn delete_group(self, name: &str) -> Result<AffectedCount> {
        #[derive(Serialize)]
        struct Body<'a> {
            name: &'a str,
        }

        self.post_object("groups/delete", Some(&Body { name }))
            .await
    }

    /// Resets a group's traffic baseline without resetting client counters.
    ///
    /// # Errors
    ///
    /// Returns an error when reset or decoding fails.
    pub async fn reset_group_traffic(self, name: &str) -> Result<GroupName> {
        #[derive(Serialize)]
        struct Body<'a> {
            name: &'a str,
        }

        self.post_object("groups/resetTraffic", Some(&Body { name }))
            .await
    }

    /// Adds multiple clients to a group, creating it if needed.
    ///
    /// # Errors
    ///
    /// Returns an error when validation, update, or decoding fails.
    pub async fn add_to_group(
        self,
        emails: &[impl AsRef<str>],
        group: &str,
    ) -> Result<AffectedCount> {
        #[derive(Serialize)]
        struct Body<'a> {
            emails: &'a [String],
            group: &'a str,
        }

        let emails = owned_strings(emails);
        self.post_object(
            "groups/bulkAdd",
            Some(&Body {
                emails: &emails,
                group,
            }),
        )
        .await
    }

    /// Removes the group label from multiple clients.
    ///
    /// # Errors
    ///
    /// Returns an error when update or decoding fails.
    pub async fn remove_from_group(self, emails: &[impl AsRef<str>]) -> Result<AffectedCount> {
        let emails = owned_strings(emails);
        self.post_object("groups/bulkRemove", Some(&EmailsBody { emails: &emails }))
            .await
    }

    async fn get_object<T>(self, suffix: &str) -> Result<T>
    where
        T: DeserializeOwned,
    {
        let path = format!("{ROOT}/{suffix}");
        let envelope = self
            .client
            .execute::<T, ()>(Method::GET, &path, None, AuthenticationScope::PanelApi)
            .await?;
        self.required_object(Method::GET, &path, envelope)
    }

    async fn query_object<T: DeserializeOwned, Q: Serialize>(
        self,
        method: Method,
        suffix: &str,
        query: &Q,
    ) -> Result<T> {
        let path = format!("{ROOT}/{suffix}");
        let envelope = self
            .client
            .execute_query(method.clone(), &path, query, AuthenticationScope::PanelApi)
            .await?;
        self.required_object(method, &path, envelope)
    }

    async fn query_json_object<T: DeserializeOwned, Q: Serialize, B: Serialize>(
        self,
        method: Method,
        suffix: &str,
        query: &Q,
        body: &B,
    ) -> Result<T> {
        let path = format!("{ROOT}/{suffix}");
        let envelope = self
            .client
            .execute_query_json(
                method.clone(),
                &path,
                query,
                body,
                AuthenticationScope::PanelApi,
            )
            .await?;
        self.required_object(method, &path, envelope)
    }

    async fn post_object<T, B>(self, suffix: &str, body: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.standard_errors().post_report(suffix, body).await
    }

    async fn post_status<B: Serialize + ?Sized>(
        self,
        suffix: &str,
        body: &B,
    ) -> Result<ClientMutationStatus> {
        Ok(self
            .standard_errors()
            .write_report(suffix, body)
            .await?
            .unwrap_or_default())
    }

    async fn write_report<T: DeserializeOwned, B>(self, suffix: &str, body: &B) -> Result<Option<T>>
    where
        B: Serialize + ?Sized,
    {
        let path = format!("{ROOT}/{suffix}");
        Ok(self.post_envelope(&path, Some(body)).await?.obj)
    }

    async fn post_report<T, B>(self, suffix: &str, body: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let path = format!("{ROOT}/{suffix}");
        let envelope = self.post_envelope(&path, body).await?;
        self.required_object(Method::POST, &path, envelope)
    }

    async fn post_envelope<T, B>(self, path: &str, body: Option<&B>) -> Result<ApiResponse<T>>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        self.client
            .execute_json(
                Method::POST,
                path,
                body,
                AuthenticationScope::PanelApi,
                self.rejection,
                |request| request,
            )
            .await
    }

    async fn post_empty<B>(self, suffix: &str, body: Option<&B>) -> Result<()>
    where
        B: Serialize + ?Sized,
    {
        let path = format!("{ROOT}/{suffix}");
        self.client
            .execute::<Value, B>(Method::POST, &path, body, AuthenticationScope::PanelApi)
            .await?;
        Ok(())
    }

    fn required_object<T>(self, method: Method, path: &str, envelope: ApiResponse<T>) -> Result<T> {
        let url = self.client.endpoint(path)?;
        envelope.obj.ok_or_else(|| Error::MissingObject {
            method,
            url: Box::new(url),
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InboundIdsBody<'a> {
    inbound_ids: &'a [i64],
}

#[derive(Serialize)]
struct EmailsBody<'a> {
    emails: &'a [String],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BulkAttachmentBody<'a> {
    emails: &'a [String],
    inbound_ids: &'a [i64],
}

fn owned_strings(values: &[impl AsRef<str>]) -> Vec<String> {
    values
        .iter()
        .map(|value| value.as_ref().to_owned())
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PageQuery {
    page: u32,
    page_size: u16,
    #[serde(skip_serializing_if = "String::is_empty")]
    search: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    filter: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    protocol: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    inbound: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<&'static str>,
    order: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiry_from: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiry_to: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    usage_from: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    usage_to: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_renew: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_tg_id: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    has_comment: Option<&'static str>,
    #[serde(skip_serializing_if = "String::is_empty")]
    group: String,
}

impl From<&ClientPageRequest> for PageQuery {
    fn from(request: &ClientPageRequest) -> Self {
        Self {
            page: request.page,
            page_size: request.page_size,
            search: request.search.clone(),
            filter: request
                .statuses
                .iter()
                .map(|status| status.as_str())
                .collect::<Vec<_>>()
                .join(","),
            protocol: request
                .protocols
                .iter()
                .map(|protocol| protocol.as_str())
                .collect::<Vec<_>>()
                .join(","),
            inbound: join_numbers(&request.inbound_ids),
            sort: request.sort.map(super::models::ClientSort::as_str),
            order: request.order.as_str(),
            expiry_from: request.expiry_from,
            expiry_to: request.expiry_to,
            usage_from: request.usage_from,
            usage_to: request.usage_to,
            auto_renew: request
                .auto_renew
                .map(|value| if value { "on" } else { "off" }),
            has_tg_id: request
                .has_telegram_id
                .map(|value| if value { "yes" } else { "no" }),
            has_comment: request
                .has_comment
                .map(|value| if value { "yes" } else { "no" }),
            group: request.groups.join(","),
        }
    }
}

fn segment(value: &str) -> String {
    utf8_percent_encode(value, NON_ALPHANUMERIC).to_string()
}

fn valid_detach_request_id(id: &str) -> bool {
    id.len() == 36
        && id != "00000000-0000-0000-0000-000000000000"
        && id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => matches!(b,b'0'..=b'9'|b'a'..=b'f'),
        })
}

fn require_path_identifier(value: &str, operation: &str) -> Result<()> {
    if matches!(value, "." | "..") {
        return Err(Error::Configuration(format!(
            "{operation} does not support a dot-only identifier ({value:?})"
        )));
    }
    Ok(())
}

fn validate_keep_alive_for_write(keep_alive: Option<KeepAlive>) -> Result<()> {
    if let Some(KeepAlive::LegacySeconds(seconds)) = keep_alive {
        return Err(Error::Configuration(format!(
            "legacy keepalive interval {seconds} cannot be written; omit it or choose a supported interval"
        )));
    }
    Ok(())
}

fn join_numbers(values: &[i64]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

impl ClientsApi<'_> {
    /// Like [`Self::bulk_adjust`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Rejections with recognized progress return [`Error::ClientWrite`].
    /// Other panel rejections, transport failures and invalid replies also return errors.
    pub async fn bulk_adjust_detailed(
        self,
        request: &BulkAdjustRequest,
    ) -> Result<crate::BulkReport<BulkAdjustResult>> {
        self.adjust_selected(request, None).await
    }

    /// Adjust an unfiltered frozen group. Email targets cannot be mixed into a group request.
    ///
    /// # Errors
    /// Returns an error on mixed targets, an empty scope, a stale selection or a failed write.
    pub async fn adjust_group(
        self,
        group: &str,
        scope_token: &str,
        request: &BulkAdjustRequest,
    ) -> Result<crate::BulkReport<BulkAdjustResult>> {
        if !request.emails.is_empty() || group.trim().is_empty() || scope_token.trim().is_empty() {
            return Err(Error::Configuration(
                "expected only a frozen group scope".into(),
            ));
        }
        self.adjust_selected(request, Some((group, scope_token)))
            .await
    }

    /// Delete the members of an unfiltered frozen group, keeping the group itself.
    ///
    /// # Errors
    /// Returns an error on a missing or stale scope, rejection or transport failure.
    pub async fn delete_group_members(
        self,
        group: &str,
        scope_token: &str,
        policy: TrafficPolicy,
    ) -> Result<crate::BulkReport<BulkDeleteResult>> {
        if group.trim().is_empty() || scope_token.trim().is_empty() {
            return Err(Error::Configuration("missing frozen group scope".into()));
        }
        let body = serde_json::json!({
            "group": group,
            "scopeToken": scope_token,
            "keepTraffic": matches!(policy, TrafficPolicy::Keep)
        });
        self.post_report("bulkDel", Some(&body)).await
    }

    async fn adjust_selected(
        self,
        request: &BulkAdjustRequest,
        scope: Option<(&str, &str)>,
    ) -> Result<crate::BulkReport<BulkAdjustResult>> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            group: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            scope_token: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            emails: Option<&'a [String]>,
            add_days: i32,
            add_bytes: i64,
            flow: &'static str,
            #[serde(skip_serializing_if = "Option::is_none")]
            limit_hwid: Option<i32>,
            #[serde(skip_serializing_if = "str::is_empty")]
            ad_tag: &'a str,
        }

        self.post_report(
            "bulkAdjust",
            Some(&Body {
                group: scope.map(|(group, _)| group),
                scope_token: scope.map(|(_, token)| token),
                emails: scope.is_none().then_some(request.emails.as_slice()),
                add_days: request.add_days,
                add_bytes: request.add_bytes,
                flow: request.flow.as_str(),
                limit_hwid: request.limit_hwid,
                ad_tag: &request.ad_tag,
            }),
        )
        .await
    }

    /// Like [`Self::bulk_create`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_create_detailed(
        self,
        clients: &[ClientCreateRequest],
    ) -> Result<crate::BulkReport<BulkCreateResult>> {
        clients
            .iter()
            .try_for_each(|request| validate_keep_alive_for_write(request.client.keep_alive))?;
        self.post_report("bulkCreate", Some(clients)).await
    }

    /// Like [`Self::bulk_append_external_links`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_append_external_links_detailed(
        self,
        emails: &[impl AsRef<str>],
        external_links: &[ClientExternalLinkInput],
    ) -> Result<crate::BulkReport<BulkAdjustResult>> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            emails: Vec<String>,
            external_links: &'a [ClientExternalLinkInput],
        }

        self.post_report(
            "bulkAdjust",
            Some(&Body {
                emails: owned_strings(emails),
                external_links,
            }),
        )
        .await
    }

    /// Like [`Self::bulk_attach`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_attach_detailed(
        self,
        emails: &[impl AsRef<str>],
        inbound_ids: &[i64],
    ) -> Result<crate::BulkReport<BulkAttachResult>> {
        let emails = owned_strings(emails);
        self.post_report(
            "bulkAttach",
            Some(&BulkAttachmentBody {
                emails: &emails,
                inbound_ids,
            }),
        )
        .await
    }

    /// Like [`Self::bulk_detach`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_detach_detailed(
        self,
        emails: &[impl AsRef<str>],
        inbound_ids: &[i64],
    ) -> Result<crate::BulkReport<BulkDetachResult>> {
        let emails = owned_strings(emails);
        self.post_report(
            "bulkDetach",
            Some(&BulkAttachmentBody {
                emails: &emails,
                inbound_ids,
            }),
        )
        .await
    }

    /// Like [`Self::bulk_delete`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_delete_detailed(
        self,
        emails: &[impl AsRef<str>],
        keep_traffic: bool,
    ) -> Result<crate::BulkReport<BulkDeleteResult>> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Body<'a> {
            emails: &'a [String],
            keep_traffic: bool,
        }

        let emails = owned_strings(emails);
        self.post_report(
            "bulkDel",
            Some(&Body {
                emails: &emails,
                keep_traffic,
            }),
        )
        .await
    }

    /// Like [`Self::bulk_enable`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_enable_detailed(
        self,
        emails: &[impl AsRef<str>],
    ) -> Result<crate::BulkReport<BulkSetEnabledResult>> {
        let emails = owned_strings(emails);
        self.post_report("bulkEnable", Some(&EmailsBody { emails: &emails }))
            .await
    }

    /// Like [`Self::bulk_disable`], retaining node results and full skip counts.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_disable_detailed(
        self,
        emails: &[impl AsRef<str>],
    ) -> Result<crate::BulkReport<BulkSetEnabledResult>> {
        let emails = owned_strings(emails);
        self.post_report("bulkDisable", Some(&EmailsBody { emails: &emails }))
            .await
    }

    /// Read email suggestions for the supplied search text.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn user_suggestions(self, search: &str) -> Result<crate::ClientEmailSuggestions> {
        self.query_object(Method::GET, "userSuggestions", &[("search", search)])
            .await
    }

    /// Look up subscription identities. Lookup failures remain errors.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn lookup_sub_links(
        self,
        emails: &[String],
    ) -> Result<Vec<crate::ClientSubLinkIdentity>> {
        self.post_object("subLinks/lookup", Some(&EmailsBody { emails }))
            .await
    }

    /// Read one stable cursor page of the unattached client audit.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn unattached_audit(
        self,
        after_id: i64,
        limit: u32,
        include_summary: bool,
    ) -> Result<crate::UnattachedClientAuditReport> {
        self.query_object(
            Method::GET,
            "unattachedAudit",
            &[
                ("afterId", after_id.to_string()),
                ("limit", limit.to_string()),
                ("includeSummary", include_summary.to_string()),
            ],
        )
        .await
    }

    /// Read a page within an optional frozen detach scope.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn detach_candidates(
        self,
        inbound_id: i64,
        page: u32,
        search: &str,
        scope_token: Option<&str>,
    ) -> Result<crate::DetachCandidatePage> {
        let mut query = vec![
            ("inboundId", inbound_id.to_string()),
            ("page", page.to_string()),
            ("search", search.to_owned()),
        ];
        if let Some(token) = scope_token {
            query.push(("scopeToken", token.to_owned()));
        }
        self.query_object(Method::GET, "detachCandidates", &query)
            .await
    }

    /// Freeze membership for a detach operation. Review the count before submitting.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn freeze_detach(self, inbound_id: i64) -> Result<crate::DetachScopeSummary> {
        self.post_object(
            "detachCandidates/freeze",
            Some(&serde_json::json!({"inboundId":inbound_id})),
        )
        .await
    }

    /// Submit one detach job. The request ID must be a canonical lowercase,
    /// nonzero UUID. Keep it with the original scope.
    /// No automatic resubmission or scope refresh is performed.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn start_bulk_detach(
        self,
        request_id: &str,
        inbound_id: i64,
        selection: &crate::DetachSelection,
    ) -> Result<crate::DetachJob> {
        if !valid_detach_request_id(request_id) || inbound_id <= 0 {
            return Err(Error::Configuration(
                "expected a canonical nonzero UUID and positive inbound ID".into(),
            ));
        }
        let body = serde_json::json!({
            "requestId": request_id,
            "inboundIds": [inbound_id],
            "selection": selection
        });
        self.post_report("bulkDetach", Some(&body)).await
    }

    /// Poll once. An expired job is not evidence that the mutation failed.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn bulk_detach_status(self, job_id: &str) -> Result<crate::DetachJobStatus> {
        require_path_identifier(job_id, "bulk detach")?;
        self.get_object(&format!("bulkDetach/{}", segment(job_id)))
            .await
    }

    /// List eligible clients or freeze the filtered group selection.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn group_client_page(
        self,
        query: &crate::GroupPageQuery,
    ) -> Result<crate::GroupClientPage> {
        self.query_object(Method::GET, "groups/clientPage", query)
            .await
    }

    /// Add a reviewed selection using the frozen group scope.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn group_bulk_add(
        self,
        group: &str,
        selection: &crate::GroupSelection,
    ) -> Result<AffectedCount> {
        self.post_report(
            "groups/bulkAdd",
            Some(&serde_json::json!({"group":group,"selection":selection})),
        )
        .await
    }

    /// Remove a reviewed selection using the frozen group scope.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn group_bulk_remove(
        self,
        group: &str,
        selection: &crate::GroupSelection,
    ) -> Result<AffectedCount> {
        self.post_report(
            "groups/bulkRemove",
            Some(&serde_json::json!({"group":group,"selection":selection})),
        )
        .await
    }

    /// Add clients attached to one inbound to the named group.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn group_add_inbound(self, group: &str, inbound_id: i64) -> Result<AffectedCount> {
        self.post_report(
            "groups/bulkAdd",
            Some(&serde_json::json!({"group":group,"inboundId":inbound_id})),
        )
        .await
    }

    /// Download the sensitive tab-separated subscription export under the download limit.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn group_sub_links_tsv(self, group: &str) -> Result<Vec<u8>> {
        let (headers, bytes) = self
            .client
            .read_bytes(
                Method::GET,
                "panel/api/clients/groups/subLinks/export",
                AuthenticationScope::PanelApi,
                self.client.download_body_limit(),
                crate::transport::ErrorUrlPolicy::Redact,
                |r| r.query(&[("group", group)]),
            )
            .await?;
        if !headers
            .get(reqwest::header::CONTENT_TYPE)
            .is_some_and(|v| v.as_bytes().starts_with(b"text/"))
        {
            return Err(Error::Configuration(
                "unexpected subscription export format".into(),
            ));
        }
        Ok(bytes)
    }

    /// Bind a deletion to the original node record. Requires node push mode.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn delete_binding(self, email: &str, identity: &str) -> Result<crate::DeleteBinding> {
        self.client.require_node_push()?;
        self.query_object(
            Method::GET,
            "get",
            &[("email", email), ("deleteBinding", identity)],
        )
        .await
    }

    /// Delete only the bound replica. Keep the original record ID on reconciliation.
    /// Zero explicitly requests the panel’s absence check.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn delete_bound(
        self,
        email: &str,
        identity: &str,
        record_id: i64,
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        self.client.require_node_push()?;
        if record_id < 0 {
            return Err(Error::Configuration("negative record ID".into()));
        }
        let record_id = record_id.to_string();
        self.delete_report(
            Method::DELETE,
            &[
                ("email", email),
                ("identity", identity),
                ("recordId", &record_id),
            ],
        )
        .await
    }

    /// Delete by email with optional node outcome reporting. A null result acknowledges only the local request.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn delete_detailed(
        self,
        email: &str,
        policy: TrafficPolicy,
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        let keep = if matches!(policy, TrafficPolicy::Keep) {
            "1"
        } else {
            "0"
        };
        self.delete_report(
            Method::POST,
            &[
                ("email", email),
                ("keepTraffic", keep),
                ("deleteOutcome", "1"),
            ],
        )
        .await
    }

    async fn delete_report(
        self,
        method: Method,
        query: &[(&str, &str)],
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        let envelope = self
            .client
            .execute_json(
                method,
                "panel/api/clients/del",
                None::<&()>,
                AuthenticationScope::PanelApi,
                self.rejection,
                |request| request.query(query),
            )
            .await?;
        Ok(envelope.obj)
    }

    /// Conditionally retire an owned replica with its frozen identity and master GUID.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn retire_replica(
        self,
        email: &str,
        identity: &str,
        master_guid: &str,
    ) -> Result<crate::ReplicaRetirement> {
        let path = "panel/api/clients/retireReplica";
        let response = self
            .client
            .execute_master(
                path,
                master_guid,
                &serde_json::json!({"email":email,"identity":identity,"masterGuid":master_guid}),
                self.rejection,
            )
            .await?;
        self.required_object(Method::POST, path, response)
    }

    /// Like [`Self::create`] but keeps null distinct from node confirmation.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn create_detailed(
        self,
        request: &ClientCreateRequest,
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        validate_keep_alive_for_write(request.client.keep_alive)?;
        self.write_report("add", request).await
    }

    /// Like [`Self::attach`] but keeps null distinct from node confirmation.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn attach_detailed(
        self,
        email: &str,
        inbound_ids: &[i64],
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        self.write_report(
            &format!("{}/attach", segment(email)),
            &InboundIdsBody { inbound_ids },
        )
        .await
    }

    /// Like [`Self::detach`] but keeps null distinct from node confirmation.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn detach_detailed(
        self,
        email: &str,
        inbound_ids: &[i64],
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        self.write_report(
            &format!("{}/detach", segment(email)),
            &InboundIdsBody { inbound_ids },
        )
        .await
    }

    /// Write the requested fields and retain per-node outcomes for reconciliation.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn update_detailed(
        self,
        email: &str,
        body: &ClientConfig,
        inbound_ids: &[i64],
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        validate_keep_alive_for_write(body.keep_alive)?;
        self.update_report(email, body, inbound_ids).await
    }

    /// Write the requested fields and retain per-node outcomes for reconciliation.
    ///
    /// # Errors
    /// Returns an error on rejection, transport failure or an invalid response.
    pub async fn patch_detailed(
        self,
        email: &str,
        body: &super::ClientPatch,
        inbound_ids: &[i64],
    ) -> Result<Option<crate::ClientNodeApplyResponse>> {
        validate_keep_alive_for_write(body.keep_alive)?;
        self.update_report(email, body, inbound_ids).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClientSort, ClientStatusFilter, InboundProtocol, SortOrder};

    #[test]
    fn path_segments_encode_reserved_and_unicode_characters() {
        assert_eq!(
            segment("alice+ops@example.com/a b"),
            "alice%2Bops%40example%2Ecom%2Fa%20b"
        );
        assert_eq!(segment("группа"), "%D0%B3%D1%80%D1%83%D0%BF%D0%BF%D0%B0");
    }

    /// Checks that typed page filters serialize to the query names and values accepted by 3x-ui.
    #[test]
    fn page_request_uses_actual_v385_query_vocabulary() {
        let request = ClientPageRequest {
            statuses: vec![ClientStatusFilter::Online, ClientStatusFilter::Expiring],
            protocols: vec![InboundProtocol::Vless],
            inbound_ids: vec![3, 5],
            sort: Some(ClientSort::LastOnline),
            order: SortOrder::Descending,
            auto_renew: Some(true),
            has_telegram_id: Some(false),
            groups: vec!["Tier A".to_owned(), "Internal".to_owned()],
            ..ClientPageRequest::default()
        };
        let value = serde_json::to_value(PageQuery::from(&request)).unwrap();
        assert_eq!(value["filter"], "online,expiring");
        assert_eq!(value["protocol"], "vless");
        assert_eq!(value["inbound"], "3,5");
        assert_eq!(value["sort"], "lastOnline");
        assert_eq!(value["order"], "descend");
        assert_eq!(value["autoRenew"], "on");
        assert_eq!(value["hasTgId"], "no");
        assert_eq!(value["group"], "Tier A,Internal");
    }
}
