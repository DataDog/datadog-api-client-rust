// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// GetErrorTrackingIngestionSummaryOptionalParams is a struct for passing parameters to the method [`ErrorTrackingAPI::get_error_tracking_ingestion_summary`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetErrorTrackingIngestionSummaryOptionalParams {
    /// Event search query to scope the ingestion summary.
    pub filter_query: Option<String>,
    /// Comma-separated list of sources to include. Allowed values are `apm`, `logs`, `rum`, and `llmobs`.
    pub filter_source: Option<Vec<crate::datadogV2::model::ErrorTrackingIngestionSource>>,
}

impl GetErrorTrackingIngestionSummaryOptionalParams {
    /// Event search query to scope the ingestion summary.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Comma-separated list of sources to include. Allowed values are `apm`, `logs`, `rum`, and `llmobs`.
    pub fn filter_source(
        mut self,
        value: Vec<crate::datadogV2::model::ErrorTrackingIngestionSource>,
    ) -> Self {
        self.filter_source = Some(value);
        self
    }
}

/// GetErrorTrackingIssueImpactedAccountsOptionalParams is a struct for passing parameters to the method [`ErrorTrackingAPI::get_error_tracking_issue_impacted_accounts`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetErrorTrackingIssueImpactedAccountsOptionalParams {
    /// Error search query that narrows the issue's errors. Only matching errors are counted. Parentheses must be
    /// balanced.
    pub filter_query: Option<String>,
    /// Comma-separated list of Product Analytics segment IDs to count the impact on. Up to 10 segments in total with
    /// `filter[segment_names]`. Segments that aren't enabled in the organization for the requested entity are
    /// ignored.
    pub filter_segment_ids: Option<Vec<String>>,
    /// Comma-separated list of Product Analytics segment names to count the impact on, case-insensitive. Up to 10
    /// segments in total with `filter[segment_ids]`.
    pub filter_segment_names: Option<Vec<String>>,
    /// Whether to list only the entries that belong to at least one requested segment. Without requested segments,
    /// no entries are listed.
    pub filter_segment_only: Option<bool>,
    /// Maximum number of most affected entries to list. Entries of the requested segments can be listed in addition:
    /// see `accounts` and `users` in the response.
    pub page_size: Option<i64>,
}

impl GetErrorTrackingIssueImpactedAccountsOptionalParams {
    /// Error search query that narrows the issue's errors. Only matching errors are counted. Parentheses must be
    /// balanced.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Comma-separated list of Product Analytics segment IDs to count the impact on. Up to 10 segments in total with
    /// `filter[segment_names]`. Segments that aren't enabled in the organization for the requested entity are
    /// ignored.
    pub fn filter_segment_ids(mut self, value: Vec<String>) -> Self {
        self.filter_segment_ids = Some(value);
        self
    }
    /// Comma-separated list of Product Analytics segment names to count the impact on, case-insensitive. Up to 10
    /// segments in total with `filter[segment_ids]`.
    pub fn filter_segment_names(mut self, value: Vec<String>) -> Self {
        self.filter_segment_names = Some(value);
        self
    }
    /// Whether to list only the entries that belong to at least one requested segment. Without requested segments,
    /// no entries are listed.
    pub fn filter_segment_only(mut self, value: bool) -> Self {
        self.filter_segment_only = Some(value);
        self
    }
    /// Maximum number of most affected entries to list. Entries of the requested segments can be listed in addition:
    /// see `accounts` and `users` in the response.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// GetErrorTrackingIssueImpactedUsersOptionalParams is a struct for passing parameters to the method [`ErrorTrackingAPI::get_error_tracking_issue_impacted_users`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetErrorTrackingIssueImpactedUsersOptionalParams {
    /// Error search query that narrows the issue's errors. Only matching errors are counted. Parentheses must be
    /// balanced.
    pub filter_query: Option<String>,
    /// Comma-separated list of Product Analytics segment IDs to count the impact on. Up to 10 segments in total with
    /// `filter[segment_names]`. Segments that aren't enabled in the organization for the requested entity are
    /// ignored.
    pub filter_segment_ids: Option<Vec<String>>,
    /// Comma-separated list of Product Analytics segment names to count the impact on, case-insensitive. Up to 10
    /// segments in total with `filter[segment_ids]`.
    pub filter_segment_names: Option<Vec<String>>,
    /// Whether to list only the entries that belong to at least one requested segment. Without requested segments,
    /// no entries are listed.
    pub filter_segment_only: Option<bool>,
    /// Maximum number of most affected entries to list. Entries of the requested segments can be listed in addition:
    /// see `accounts` and `users` in the response.
    pub page_size: Option<i64>,
}

impl GetErrorTrackingIssueImpactedUsersOptionalParams {
    /// Error search query that narrows the issue's errors. Only matching errors are counted. Parentheses must be
    /// balanced.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Comma-separated list of Product Analytics segment IDs to count the impact on. Up to 10 segments in total with
    /// `filter[segment_names]`. Segments that aren't enabled in the organization for the requested entity are
    /// ignored.
    pub fn filter_segment_ids(mut self, value: Vec<String>) -> Self {
        self.filter_segment_ids = Some(value);
        self
    }
    /// Comma-separated list of Product Analytics segment names to count the impact on, case-insensitive. Up to 10
    /// segments in total with `filter[segment_ids]`.
    pub fn filter_segment_names(mut self, value: Vec<String>) -> Self {
        self.filter_segment_names = Some(value);
        self
    }
    /// Whether to list only the entries that belong to at least one requested segment. Without requested segments,
    /// no entries are listed.
    pub fn filter_segment_only(mut self, value: bool) -> Self {
        self.filter_segment_only = Some(value);
        self
    }
    /// Maximum number of most affected entries to list. Entries of the requested segments can be listed in addition:
    /// see `accounts` and `users` in the response.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// GetIssueOptionalParams is a struct for passing parameters to the method [`ErrorTrackingAPI::get_issue`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetIssueOptionalParams {
    /// Comma-separated list of relationship objects that should be included in the response.
    /// Possible values are `assignee`, `bits_investigation`, `case`, `lifecycle`, `pull_requests`, `samples`,
    /// `team_owners`, and `watches`.
    /// Values must not contain spaces. `case` and `assignee` return nothing, without an error, if the caller lacks the `cases_read` permission.
    /// `case` doesn't include the case's comments: read them with the Case Management `ListCaseTimeline` endpoint, using the case ID.
    pub include: Option<Vec<crate::datadogV2::model::GetIssueIncludeQueryParameterItem>>,
    /// Comma-separated list of biases used to pick the samples returned with `include=samples`.
    /// Requires `include=samples`. Defaults to all biases.
    pub filter_samples_biases: Option<Vec<crate::datadogV2::model::IssueSampleBias>>,
}

impl GetIssueOptionalParams {
    /// Comma-separated list of relationship objects that should be included in the response.
    /// Possible values are `assignee`, `bits_investigation`, `case`, `lifecycle`, `pull_requests`, `samples`,
    /// `team_owners`, and `watches`.
    /// Values must not contain spaces. `case` and `assignee` return nothing, without an error, if the caller lacks the `cases_read` permission.
    /// `case` doesn't include the case's comments: read them with the Case Management `ListCaseTimeline` endpoint, using the case ID.
    pub fn include(
        mut self,
        value: Vec<crate::datadogV2::model::GetIssueIncludeQueryParameterItem>,
    ) -> Self {
        self.include = Some(value);
        self
    }
    /// Comma-separated list of biases used to pick the samples returned with `include=samples`.
    /// Requires `include=samples`. Defaults to all biases.
    pub fn filter_samples_biases(
        mut self,
        value: Vec<crate::datadogV2::model::IssueSampleBias>,
    ) -> Self {
        self.filter_samples_biases = Some(value);
        self
    }
}

/// ListErrorTrackingSkipReasonsOptionalParams is a struct for passing parameters to the method [`ErrorTrackingAPI::list_error_tracking_skip_reasons`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListErrorTrackingSkipReasonsOptionalParams {
    /// Comma-separated list of skip reason IDs to return.
    pub filter_id: Option<Vec<String>>,
    /// Comma-separated list of sources to include. Allowed values are `apm`, `logs`, `rum`, and `llmobs`.
    pub filter_source: Option<Vec<crate::datadogV2::model::ErrorTrackingIngestionSource>>,
}

impl ListErrorTrackingSkipReasonsOptionalParams {
    /// Comma-separated list of skip reason IDs to return.
    pub fn filter_id(mut self, value: Vec<String>) -> Self {
        self.filter_id = Some(value);
        self
    }
    /// Comma-separated list of sources to include. Allowed values are `apm`, `logs`, `rum`, and `llmobs`.
    pub fn filter_source(
        mut self,
        value: Vec<crate::datadogV2::model::ErrorTrackingIngestionSource>,
    ) -> Self {
        self.filter_source = Some(value);
        self
    }
}

/// SearchIssuesOptionalParams is a struct for passing parameters to the method [`ErrorTrackingAPI::search_issues`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct SearchIssuesOptionalParams {
    /// Comma-separated list of relationship objects that should be included in the response. Possible values are
    /// `issue`, `issue.assignee`, `issue.bits_investigation`, `issue.case`, `issue.impacted_sessions`,
    /// `issue.impacted_users`, `issue.pull_requests`, `issue.team_owners`, and `issue.watches`.
    /// Search results don't include curated samples.
    pub include: Option<Vec<crate::datadogV2::model::SearchIssuesIncludeQueryParameterItem>>,
}

impl SearchIssuesOptionalParams {
    /// Comma-separated list of relationship objects that should be included in the response. Possible values are
    /// `issue`, `issue.assignee`, `issue.bits_investigation`, `issue.case`, `issue.impacted_sessions`,
    /// `issue.impacted_users`, `issue.pull_requests`, `issue.team_owners`, and `issue.watches`.
    /// Search results don't include curated samples.
    pub fn include(
        mut self,
        value: Vec<crate::datadogV2::model::SearchIssuesIncludeQueryParameterItem>,
    ) -> Self {
        self.include = Some(value);
        self
    }
}

/// AddErrorTrackingIssueTeamOwnerError is a struct for typed errors of method [`ErrorTrackingAPI::add_error_tracking_issue_team_owner`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AddErrorTrackingIssueTeamOwnerError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteIssueAssigneeError is a struct for typed errors of method [`ErrorTrackingAPI::delete_issue_assignee`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteIssueAssigneeError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetErrorTrackingIngestionSummaryError is a struct for typed errors of method [`ErrorTrackingAPI::get_error_tracking_ingestion_summary`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetErrorTrackingIngestionSummaryError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetErrorTrackingIssueImpactedAccountsError is a struct for typed errors of method [`ErrorTrackingAPI::get_error_tracking_issue_impacted_accounts`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetErrorTrackingIssueImpactedAccountsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetErrorTrackingIssueImpactedUsersError is a struct for typed errors of method [`ErrorTrackingAPI::get_error_tracking_issue_impacted_users`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetErrorTrackingIssueImpactedUsersError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetIssueError is a struct for typed errors of method [`ErrorTrackingAPI::get_issue`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetIssueError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetIssueImpactError is a struct for typed errors of method [`ErrorTrackingAPI::get_issue_impact`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetIssueImpactError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListErrorTrackingSkipReasonsError is a struct for typed errors of method [`ErrorTrackingAPI::list_error_tracking_skip_reasons`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListErrorTrackingSkipReasonsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// RemoveErrorTrackingIssueTeamOwnerError is a struct for typed errors of method [`ErrorTrackingAPI::remove_error_tracking_issue_team_owner`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RemoveErrorTrackingIssueTeamOwnerError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SearchIssuesError is a struct for typed errors of method [`ErrorTrackingAPI::search_issues`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchIssuesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SnoozeIssueError is a struct for typed errors of method [`ErrorTrackingAPI::snooze_issue`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SnoozeIssueError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateIssueAssigneeError is a struct for typed errors of method [`ErrorTrackingAPI::update_issue_assignee`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateIssueAssigneeError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateIssueStateError is a struct for typed errors of method [`ErrorTrackingAPI::update_issue_state`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateIssueStateError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// View and manage issues within Error Tracking. See the [Error Tracking page](<https://docs.datadoghq.com/error_tracking/>) for more information.
#[derive(Debug, Clone)]
pub struct ErrorTrackingAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for ErrorTrackingAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl ErrorTrackingAPI {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config(config: datadog::Configuration) -> Self {
        let reqwest_client_builder = {
            let builder = config.apply_headers(reqwest::Client::builder());
            #[cfg(not(target_arch = "wasm32"))]
            let builder = if let Some(proxy_url) = &config.proxy_url {
                builder.proxy(reqwest::Proxy::all(proxy_url).expect("Failed to parse proxy URL"))
            } else {
                builder
            };
            builder
        };

        let middleware_client_builder = {
            let builder =
                reqwest_middleware::ClientBuilder::new(reqwest_client_builder.build().unwrap());
            #[cfg(feature = "retry")]
            let builder = if config.enable_retry {
                struct RetryableStatus;
                impl reqwest_retry::RetryableStrategy for RetryableStatus {
                    fn handle(
                        &self,
                        res: &Result<reqwest::Response, reqwest_middleware::Error>,
                    ) -> Option<reqwest_retry::Retryable> {
                        match res {
                            Ok(success) => reqwest_retry::default_on_request_success(success),
                            Err(_) => None,
                        }
                    }
                }
                let backoff_policy = reqwest_retry::policies::ExponentialBackoff::builder()
                    .build_with_max_retries(config.max_retries);

                let retry_middleware =
                    reqwest_retry::RetryTransientMiddleware::new_with_policy_and_strategy(
                        backoff_policy,
                        RetryableStatus,
                    );

                builder.with(retry_middleware)
            } else {
                builder
            };
            builder
        };

        let client = middleware_client_builder.build();

        Self { config, client }
    }

    pub fn with_client_and_config(
        config: datadog::Configuration,
        client: reqwest_middleware::ClientWithMiddleware,
    ) -> Self {
        Self { config, client }
    }

    /// Add a team as an owner of an issue by `issue_id`, with the `manual` reason. Adding a team that already owns the
    /// issue keeps its current reason. The response includes the issue's team owners.
    pub async fn add_error_tracking_issue_team_owner(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueAddTeamOwnerRequest,
    ) -> Result<
        crate::datadogV2::model::IssueResponse,
        datadog::Error<AddErrorTrackingIssueTeamOwnerError>,
    > {
        match self
            .add_error_tracking_issue_team_owner_with_http_info(issue_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Add a team as an owner of an issue by `issue_id`, with the `manual` reason. Adding a team that already owns the
    /// issue keeps its current reason. The response includes the issue's team owners.
    pub async fn add_error_tracking_issue_team_owner_with_http_info(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueAddTeamOwnerRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueResponse>,
        datadog::Error<AddErrorTrackingIssueTeamOwnerError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.add_error_tracking_issue_team_owner";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.add_error_tracking_issue_team_owner' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/team_owners",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueResponse>(&local_content) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<AddErrorTrackingIssueTeamOwnerError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Remove the assignee of an issue by `issue_id`.
    pub async fn delete_issue_assignee(
        &self,
        issue_id: String,
    ) -> Result<(), datadog::Error<DeleteIssueAssigneeError>> {
        match self.delete_issue_assignee_with_http_info(issue_id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Remove the assignee of an issue by `issue_id`.
    pub async fn delete_issue_assignee_with_http_info(
        &self,
        issue_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteIssueAssigneeError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_issue_assignee";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/assignee",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<DeleteIssueAssigneeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get counts of tracked and skipped errors per source over a time window, along with top breakdowns and event
    /// search queries for each entry.
    /// The response omits sources that you don't have read access to.
    pub async fn get_error_tracking_ingestion_summary(
        &self,
        filter_from: i64,
        filter_to: i64,
        params: GetErrorTrackingIngestionSummaryOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ErrorTrackingIngestionSummaryResponse,
        datadog::Error<GetErrorTrackingIngestionSummaryError>,
    > {
        match self
            .get_error_tracking_ingestion_summary_with_http_info(filter_from, filter_to, params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get counts of tracked and skipped errors per source over a time window, along with top breakdowns and event
    /// search queries for each entry.
    /// The response omits sources that you don't have read access to.
    pub async fn get_error_tracking_ingestion_summary_with_http_info(
        &self,
        filter_from: i64,
        filter_to: i64,
        params: GetErrorTrackingIngestionSummaryOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ErrorTrackingIngestionSummaryResponse>,
        datadog::Error<GetErrorTrackingIngestionSummaryError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_error_tracking_ingestion_summary";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_error_tracking_ingestion_summary' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_query = params.filter_query;
        let filter_source = params.filter_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/ingestion/summary",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("filter[from]", &filter_from.to_string())]);
        local_req_builder = local_req_builder.query(&[("filter[to]", &filter_to.to_string())]);
        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_source {
            local_req_builder = local_req_builder.query(&[(
                "filter[source]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV2::model::ErrorTrackingIngestionSummaryResponse,
            >(&local_content)
            {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetErrorTrackingIngestionSummaryError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the accounts affected by an issue over a time window, most errors first, and the impact on the requested
    /// Product Analytics account segments.
    /// Returns 400 for a missing or invalid time window, or an invalid filter or `page[size]`. Returns 403 if the
    /// caller lacks the `error_tracking_read` or `rum_apps_read` permission, or does not have access to the issue's
    /// data. Returns 404 if the issue doesn't exist.
    pub async fn get_error_tracking_issue_impacted_accounts(
        &self,
        issue_id: String,
        filter_from: i64,
        filter_to: i64,
        params: GetErrorTrackingIssueImpactedAccountsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::IssueImpactedAccountsResponse,
        datadog::Error<GetErrorTrackingIssueImpactedAccountsError>,
    > {
        match self
            .get_error_tracking_issue_impacted_accounts_with_http_info(
                issue_id,
                filter_from,
                filter_to,
                params,
            )
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get the accounts affected by an issue over a time window, most errors first, and the impact on the requested
    /// Product Analytics account segments.
    /// Returns 400 for a missing or invalid time window, or an invalid filter or `page[size]`. Returns 403 if the
    /// caller lacks the `error_tracking_read` or `rum_apps_read` permission, or does not have access to the issue's
    /// data. Returns 404 if the issue doesn't exist.
    pub async fn get_error_tracking_issue_impacted_accounts_with_http_info(
        &self,
        issue_id: String,
        filter_from: i64,
        filter_to: i64,
        params: GetErrorTrackingIssueImpactedAccountsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueImpactedAccountsResponse>,
        datadog::Error<GetErrorTrackingIssueImpactedAccountsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_error_tracking_issue_impacted_accounts";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_error_tracking_issue_impacted_accounts' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_query = params.filter_query;
        let filter_segment_ids = params.filter_segment_ids;
        let filter_segment_names = params.filter_segment_names;
        let filter_segment_only = params.filter_segment_only;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/impact/accounts",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("filter[from]", &filter_from.to_string())]);
        local_req_builder = local_req_builder.query(&[("filter[to]", &filter_to.to_string())]);
        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_segment_ids {
            local_req_builder = local_req_builder.query(&[(
                "filter[segment_ids]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };
        if let Some(ref local) = filter_segment_names {
            local_req_builder = local_req_builder.query(&[(
                "filter[segment_names]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_segment_only {
            local_req_builder = local_req_builder
                .query(&[("filter[segment_only]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueImpactedAccountsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetErrorTrackingIssueImpactedAccountsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the users affected by an issue over a time window, most errors first, and the impact on the requested
    /// Product Analytics user segments.
    /// Returns 400 for a missing or invalid time window, or an invalid filter or `page[size]`. Returns 403 if the
    /// caller lacks the `error_tracking_read` or `rum_apps_read` permission, or does not have access to the issue's
    /// data. Returns 404 if the issue doesn't exist.
    pub async fn get_error_tracking_issue_impacted_users(
        &self,
        issue_id: String,
        filter_from: i64,
        filter_to: i64,
        params: GetErrorTrackingIssueImpactedUsersOptionalParams,
    ) -> Result<
        crate::datadogV2::model::IssueImpactedUsersResponse,
        datadog::Error<GetErrorTrackingIssueImpactedUsersError>,
    > {
        match self
            .get_error_tracking_issue_impacted_users_with_http_info(
                issue_id,
                filter_from,
                filter_to,
                params,
            )
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get the users affected by an issue over a time window, most errors first, and the impact on the requested
    /// Product Analytics user segments.
    /// Returns 400 for a missing or invalid time window, or an invalid filter or `page[size]`. Returns 403 if the
    /// caller lacks the `error_tracking_read` or `rum_apps_read` permission, or does not have access to the issue's
    /// data. Returns 404 if the issue doesn't exist.
    pub async fn get_error_tracking_issue_impacted_users_with_http_info(
        &self,
        issue_id: String,
        filter_from: i64,
        filter_to: i64,
        params: GetErrorTrackingIssueImpactedUsersOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueImpactedUsersResponse>,
        datadog::Error<GetErrorTrackingIssueImpactedUsersError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_error_tracking_issue_impacted_users";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_error_tracking_issue_impacted_users' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_query = params.filter_query;
        let filter_segment_ids = params.filter_segment_ids;
        let filter_segment_names = params.filter_segment_names;
        let filter_segment_only = params.filter_segment_only;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/impact/users",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("filter[from]", &filter_from.to_string())]);
        local_req_builder = local_req_builder.query(&[("filter[to]", &filter_to.to_string())]);
        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_segment_ids {
            local_req_builder = local_req_builder.query(&[(
                "filter[segment_ids]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };
        if let Some(ref local) = filter_segment_names {
            local_req_builder = local_req_builder.query(&[(
                "filter[segment_names]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };
        if let Some(ref local_query_param) = filter_segment_only {
            local_req_builder = local_req_builder
                .query(&[("filter[segment_only]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueImpactedUsersResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetErrorTrackingIssueImpactedUsersError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieve the full details for a specific error tracking issue, including attributes and relationships.
    /// Returns 403 if the caller lacks the `error_tracking_read` permission or does not have access to the issue's data.
    pub async fn get_issue(
        &self,
        issue_id: String,
        params: GetIssueOptionalParams,
    ) -> Result<crate::datadogV2::model::IssueResponse, datadog::Error<GetIssueError>> {
        match self.get_issue_with_http_info(issue_id, params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Retrieve the full details for a specific error tracking issue, including attributes and relationships.
    /// Returns 403 if the caller lacks the `error_tracking_read` permission or does not have access to the issue's data.
    pub async fn get_issue_with_http_info(
        &self,
        issue_id: String,
        params: GetIssueOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueResponse>,
        datadog::Error<GetIssueError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_issue";

        // unbox and build optional parameters
        let include = params.include;
        let filter_samples_biases = params.filter_samples_biases;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local) = include {
            local_req_builder = local_req_builder.query(&[(
                "include",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };
        if let Some(ref local) = filter_samples_biases {
            local_req_builder = local_req_builder.query(&[(
                "filter[samples.biases]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueResponse>(&local_content) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetIssueError> = serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get an issue's impact over a time window: its error counts by source, and the users, sessions, accounts,
    /// RUM views, and endpoints it affects most.
    /// Returns 403 if the caller lacks the `error_tracking_read` permission or does not have access to the issue's
    /// data.
    pub async fn get_issue_impact(
        &self,
        issue_id: String,
        filter_from: i64,
        filter_to: i64,
    ) -> Result<crate::datadogV2::model::IssueImpactResponse, datadog::Error<GetIssueImpactError>>
    {
        match self
            .get_issue_impact_with_http_info(issue_id, filter_from, filter_to)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Get an issue's impact over a time window: its error counts by source, and the users, sessions, accounts,
    /// RUM views, and endpoints it affects most.
    /// Returns 403 if the caller lacks the `error_tracking_read` permission or does not have access to the issue's
    /// data.
    pub async fn get_issue_impact_with_http_info(
        &self,
        issue_id: String,
        filter_from: i64,
        filter_to: i64,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueImpactResponse>,
        datadog::Error<GetIssueImpactError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_issue_impact";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_issue_impact' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/impact",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        local_req_builder = local_req_builder.query(&[("filter[from]", &filter_from.to_string())]);
        local_req_builder = local_req_builder.query(&[("filter[to]", &filter_to.to_string())]);

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueImpactResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<GetIssueImpactError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the reasons Error Tracking can skip errors. Each skip reason includes its category, severity, the settings page
    /// where it's managed, and per-source explanations, resolutions, and links.
    pub async fn list_error_tracking_skip_reasons(
        &self,
        params: ListErrorTrackingSkipReasonsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ErrorTrackingSkipReasonsResponse,
        datadog::Error<ListErrorTrackingSkipReasonsError>,
    > {
        match self
            .list_error_tracking_skip_reasons_with_http_info(params)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// List the reasons Error Tracking can skip errors. Each skip reason includes its category, severity, the settings page
    /// where it's managed, and per-source explanations, resolutions, and links.
    pub async fn list_error_tracking_skip_reasons_with_http_info(
        &self,
        params: ListErrorTrackingSkipReasonsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ErrorTrackingSkipReasonsResponse>,
        datadog::Error<ListErrorTrackingSkipReasonsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_error_tracking_skip_reasons";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_error_tracking_skip_reasons' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let filter_id = params.filter_id;
        let filter_source = params.filter_source;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/ingestion/skip_reasons",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local) = filter_id {
            local_req_builder = local_req_builder.query(&[(
                "filter[id]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };
        if let Some(ref local) = filter_source {
            local_req_builder = local_req_builder.query(&[(
                "filter[source]",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::ErrorTrackingSkipReasonsResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<ListErrorTrackingSkipReasonsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Remove a team from the owners of an issue by `issue_id` and `team_id`, whatever its ownership reason. Automatic
    /// ownership does not add the team back. Removing a team that does not own the issue succeeds.
    pub async fn remove_error_tracking_issue_team_owner(
        &self,
        issue_id: String,
        team_id: String,
    ) -> Result<(), datadog::Error<RemoveErrorTrackingIssueTeamOwnerError>> {
        match self
            .remove_error_tracking_issue_team_owner_with_http_info(issue_id, team_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Remove a team from the owners of an issue by `issue_id` and `team_id`, whatever its ownership reason. Automatic
    /// ownership does not add the team back. Removing a team that does not own the issue succeeds.
    pub async fn remove_error_tracking_issue_team_owner_with_http_info(
        &self,
        issue_id: String,
        team_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<RemoveErrorTrackingIssueTeamOwnerError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.remove_error_tracking_issue_team_owner";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.remove_error_tracking_issue_team_owner' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/team_owners/{team_id}",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id),
            team_id = datadog::urlencode(team_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<RemoveErrorTrackingIssueTeamOwnerError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Search issues endpoint allows you to programmatically search for issues within your organization. This endpoint returns a list of issues that match a given search query, following the event search syntax. The search results are limited to a maximum of 100 issues per issue state.
    /// Returns 400 if neither `track` nor `persona` is specified, or if a `team_ids` value does not match an existing team.
    pub async fn search_issues(
        &self,
        body: crate::datadogV2::model::IssuesSearchRequest,
        params: SearchIssuesOptionalParams,
    ) -> Result<crate::datadogV2::model::IssuesSearchResponse, datadog::Error<SearchIssuesError>>
    {
        match self.search_issues_with_http_info(body, params).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Search issues endpoint allows you to programmatically search for issues within your organization. This endpoint returns a list of issues that match a given search query, following the event search syntax. The search results are limited to a maximum of 100 issues per issue state.
    /// Returns 400 if neither `track` nor `persona` is specified, or if a `team_ids` value does not match an existing team.
    pub async fn search_issues_with_http_info(
        &self,
        body: crate::datadogV2::model::IssuesSearchRequest,
        params: SearchIssuesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssuesSearchResponse>,
        datadog::Error<SearchIssuesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.search_issues";

        // unbox and build optional parameters
        let include = params.include;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/search",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        if let Some(ref local) = include {
            local_req_builder = local_req_builder.query(&[(
                "include",
                &local
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<String>>()
                    .join(",")
                    .to_string(),
            )]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssuesSearchResponse>(
                &local_content,
            ) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<SearchIssuesError> = serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Snooze an issue by `issue_id`: move it to `IGNORED` until a condition is met, then back to `OPEN`.
    /// The condition can be a number of occurrences, a number of distinct values of an attribute such as `@usr.id`,
    /// an elapsed time, or any or all of several conditions.
    /// Snoozing an issue that is already snoozed replaces its snooze. Updating the state of the issue with
    /// `UpdateIssueState` cancels the snooze.
    /// The response includes the watch that reopens the issue.
    pub async fn snooze_issue(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueSnoozeRequest,
    ) -> Result<crate::datadogV2::model::IssueResponse, datadog::Error<SnoozeIssueError>> {
        match self.snooze_issue_with_http_info(issue_id, body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Snooze an issue by `issue_id`: move it to `IGNORED` until a condition is met, then back to `OPEN`.
    /// The condition can be a number of occurrences, a number of distinct values of an attribute such as `@usr.id`,
    /// an elapsed time, or any or all of several conditions.
    /// Snoozing an issue that is already snoozed replaces its snooze. Updating the state of the issue with
    /// `UpdateIssueState` cancels the snooze.
    /// The response includes the watch that reopens the issue.
    pub async fn snooze_issue_with_http_info(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueSnoozeRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueResponse>,
        datadog::Error<SnoozeIssueError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.snooze_issue";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.snooze_issue' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/snooze",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueResponse>(&local_content) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<SnoozeIssueError> = serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update the assignee of an issue by `issue_id`.
    pub async fn update_issue_assignee(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueUpdateAssigneeRequest,
    ) -> Result<crate::datadogV2::model::IssueResponse, datadog::Error<UpdateIssueAssigneeError>>
    {
        match self
            .update_issue_assignee_with_http_info(issue_id, body)
            .await
        {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Update the assignee of an issue by `issue_id`.
    pub async fn update_issue_assignee_with_http_info(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueUpdateAssigneeRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueResponse>,
        datadog::Error<UpdateIssueAssigneeError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_issue_assignee";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/assignee",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueResponse>(&local_content) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateIssueAssigneeError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update the state of an issue by `issue_id`. Use this endpoint to move an issue between states such as `OPEN`, `RESOLVED`, or `IGNORED`.
    pub async fn update_issue_state(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueUpdateStateRequest,
    ) -> Result<crate::datadogV2::model::IssueResponse, datadog::Error<UpdateIssueStateError>> {
        match self.update_issue_state_with_http_info(issue_id, body).await {
            Ok(response_content) => {
                if let Some(e) = response_content.entity {
                    Ok(e)
                } else {
                    Err(datadog::Error::Serde(serde::de::Error::custom(
                        "response content was None",
                    )))
                }
            }
            Err(err) => Err(err),
        }
    }

    /// Update the state of an issue by `issue_id`. Use this endpoint to move an issue between states such as `OPEN`, `RESOLVED`, or `IGNORED`.
    pub async fn update_issue_state_with_http_info(
        &self,
        issue_id: String,
        body: crate::datadogV2::model::IssueUpdateStateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::IssueResponse>,
        datadog::Error<UpdateIssueStateError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_issue_state";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/error-tracking/issues/{issue_id}/state",
            local_configuration.get_operation_host(local_operation_id),
            issue_id = datadog::urlencode(issue_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(local_configuration.user_agent.as_str()) {
            Ok(user_agent) => headers.insert(reqwest::header::USER_AGENT, user_agent),
            Err(e) => {
                log::warn!("Failed to parse user agent header: {e}, falling back to default");
                headers.insert(
                    reqwest::header::USER_AGENT,
                    HeaderValue::from_static(datadog::DEFAULT_USER_AGENT.as_str()),
                )
            }
        };

        // build auth
        if let Some(local_key) = local_configuration.auth_keys.get("apiKeyAuth") {
            headers.insert(
                "DD-API-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-API-KEY header"),
            );
        };
        if let Some(local_key) = local_configuration.auth_keys.get("appKeyAuth") {
            headers.insert(
                "DD-APPLICATION-KEY",
                HeaderValue::from_str(local_key.key.as_str())
                    .expect("failed to parse DD-APPLICATION-KEY header"),
            );
        };

        // build body parameters
        let output = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(output, datadog::DDFormatter);
        if body.serialize(&mut ser).is_ok() {
            if let Some(content_encoding) = headers.get("Content-Encoding") {
                match content_encoding.to_str().unwrap_or_default() {
                    "gzip" => {
                        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    "deflate" => {
                        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    #[cfg(feature = "zstd")]
                    "zstd1" => {
                        let mut enc = zstd::stream::Encoder::new(Vec::new(), 0).unwrap();
                        let _ = enc.write_all(ser.into_inner().as_slice());
                        match enc.finish() {
                            Ok(buf) => {
                                local_req_builder = local_req_builder.body(buf);
                            }
                            Err(e) => return Err(datadog::Error::Io(e)),
                        }
                    }
                    _ => {
                        local_req_builder = local_req_builder.body(ser.into_inner());
                    }
                }
            } else {
                local_req_builder = local_req_builder.body(ser.into_inner());
            }
        }

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV2::model::IssueResponse>(&local_content) {
                Ok(e) => {
                    return Ok(datadog::ResponseContent {
                        status: local_status,
                        content: local_content,
                        entity: Some(e),
                    })
                }
                Err(e) => return Err(datadog::Error::Serde(e)),
            };
        } else {
            let local_entity: Option<UpdateIssueStateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }
}
