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

/// GetAgentFilteringRuleOptionalParams is a struct for passing parameters to the method [`MetricsFilteringAPI::get_agent_filtering_rule`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetAgentFilteringRuleOptionalParams {
    /// Offset of the first entry to return.
    pub page_offset: Option<i64>,
    /// Maximum number of entries to return.
    pub page_limit: Option<i64>,
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub filter_search: Option<String>,
    /// Only return entries of this type.
    pub filter_type: Option<crate::datadogV2::model::MetricAgentFilteringEntryType>,
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub sort: Option<crate::datadogV2::model::MetricFilteringEntrySort>,
}

impl GetAgentFilteringRuleOptionalParams {
    /// Offset of the first entry to return.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of entries to return.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub fn filter_search(mut self, value: String) -> Self {
        self.filter_search = Some(value);
        self
    }
    /// Only return entries of this type.
    pub fn filter_type(
        mut self,
        value: crate::datadogV2::model::MetricAgentFilteringEntryType,
    ) -> Self {
        self.filter_type = Some(value);
        self
    }
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub fn sort(mut self, value: crate::datadogV2::model::MetricFilteringEntrySort) -> Self {
        self.sort = Some(value);
        self
    }
}

/// GetServerFilteringRuleOptionalParams is a struct for passing parameters to the method [`MetricsFilteringAPI::get_server_filtering_rule`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetServerFilteringRuleOptionalParams {
    /// Offset of the first entry to return.
    pub page_offset: Option<i64>,
    /// Maximum number of entries to return.
    pub page_limit: Option<i64>,
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub filter_search: Option<String>,
    /// Only return entries of this type.
    pub filter_type: Option<crate::datadogV2::model::MetricServerFilteringEntryType>,
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub sort: Option<crate::datadogV2::model::MetricFilteringEntrySort>,
}

impl GetServerFilteringRuleOptionalParams {
    /// Offset of the first entry to return.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of entries to return.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub fn filter_search(mut self, value: String) -> Self {
        self.filter_search = Some(value);
        self
    }
    /// Only return entries of this type.
    pub fn filter_type(
        mut self,
        value: crate::datadogV2::model::MetricServerFilteringEntryType,
    ) -> Self {
        self.filter_type = Some(value);
        self
    }
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub fn sort(mut self, value: crate::datadogV2::model::MetricFilteringEntrySort) -> Self {
        self.sort = Some(value);
        self
    }
}

/// ListAgentFilteringEntriesOptionalParams is a struct for passing parameters to the method [`MetricsFilteringAPI::list_agent_filtering_entries`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListAgentFilteringEntriesOptionalParams {
    /// Offset of the first entry to return.
    pub page_offset: Option<i64>,
    /// Maximum number of entries to return.
    pub page_limit: Option<i64>,
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub filter_search: Option<String>,
    /// Only return entries of this type.
    pub filter_type: Option<crate::datadogV2::model::MetricAgentFilteringEntryType>,
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub sort: Option<crate::datadogV2::model::MetricFilteringEntrySort>,
}

impl ListAgentFilteringEntriesOptionalParams {
    /// Offset of the first entry to return.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of entries to return.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub fn filter_search(mut self, value: String) -> Self {
        self.filter_search = Some(value);
        self
    }
    /// Only return entries of this type.
    pub fn filter_type(
        mut self,
        value: crate::datadogV2::model::MetricAgentFilteringEntryType,
    ) -> Self {
        self.filter_type = Some(value);
        self
    }
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub fn sort(mut self, value: crate::datadogV2::model::MetricFilteringEntrySort) -> Self {
        self.sort = Some(value);
        self
    }
}

/// ListAgentFilteringRulesOptionalParams is a struct for passing parameters to the method [`MetricsFilteringAPI::list_agent_filtering_rules`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListAgentFilteringRulesOptionalParams {
    /// Sort by `modified_at` or `name`. Prefix with `-` for descending order. Defaults to `-modified_at`, with the most recently modified rules first. Ties are ordered by name (by most recent `modified_at` when sorting by name), then by rule ID and type.
    pub sort: Option<crate::datadogV2::model::MetricFilteringRuleSort>,
    /// Offset of the first rule to return, in sort order.
    pub page_offset: Option<i64>,
    /// Maximum number of rules to return. The default holds every rule of an organization.
    pub page_limit: Option<i64>,
}

impl ListAgentFilteringRulesOptionalParams {
    /// Sort by `modified_at` or `name`. Prefix with `-` for descending order. Defaults to `-modified_at`, with the most recently modified rules first. Ties are ordered by name (by most recent `modified_at` when sorting by name), then by rule ID and type.
    pub fn sort(mut self, value: crate::datadogV2::model::MetricFilteringRuleSort) -> Self {
        self.sort = Some(value);
        self
    }
    /// Offset of the first rule to return, in sort order.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of rules to return. The default holds every rule of an organization.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListFilteringRulesOptionalParams is a struct for passing parameters to the method [`MetricsFilteringAPI::list_filtering_rules`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListFilteringRulesOptionalParams {
    /// Sort by `modified_at` or `name`. Prefix with `-` for descending order. Defaults to `-modified_at`, with the most recently modified rules first. Ties are ordered by name (by most recent `modified_at` when sorting by name), then by rule ID and type.
    pub sort: Option<crate::datadogV2::model::MetricFilteringRuleSort>,
    /// Offset of the first rule to return, in sort order.
    pub page_offset: Option<i64>,
    /// Maximum number of rules to return. The default holds every rule of an organization.
    pub page_limit: Option<i64>,
}

impl ListFilteringRulesOptionalParams {
    /// Sort by `modified_at` or `name`. Prefix with `-` for descending order. Defaults to `-modified_at`, with the most recently modified rules first. Ties are ordered by name (by most recent `modified_at` when sorting by name), then by rule ID and type.
    pub fn sort(mut self, value: crate::datadogV2::model::MetricFilteringRuleSort) -> Self {
        self.sort = Some(value);
        self
    }
    /// Offset of the first rule to return, in sort order.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of rules to return. The default holds every rule of an organization.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// ListServerFilteringEntriesOptionalParams is a struct for passing parameters to the method [`MetricsFilteringAPI::list_server_filtering_entries`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListServerFilteringEntriesOptionalParams {
    /// Offset of the first entry to return.
    pub page_offset: Option<i64>,
    /// Maximum number of entries to return.
    pub page_limit: Option<i64>,
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub filter_search: Option<String>,
    /// Only return entries of this type.
    pub filter_type: Option<crate::datadogV2::model::MetricServerFilteringEntryType>,
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub sort: Option<crate::datadogV2::model::MetricFilteringEntrySort>,
}

impl ListServerFilteringEntriesOptionalParams {
    /// Offset of the first entry to return.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of entries to return.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Search on the entry value. A trailing `*` matches values starting with the rest; a leading `*` matches values ending with the rest; any other value matches values containing it.
    pub fn filter_search(mut self, value: String) -> Self {
        self.filter_search = Some(value);
        self
    }
    /// Only return entries of this type.
    pub fn filter_type(
        mut self,
        value: crate::datadogV2::model::MetricServerFilteringEntryType,
    ) -> Self {
        self.filter_type = Some(value);
        self
    }
    /// Order of the entries, applied after the filters and before pagination: by `value` or `updated_timestamp`, ascending, or descending with a leading `-`. An entry without `updated_timestamp` sorts as 0. Ties are broken by value ascending (when sorting by `updated_timestamp`), then by entry type. Without `sort`, entries keep their stored order: grouped by entry type (metric names, prefixes, except prefixes, except metric names), each in the order the rules store them.
    pub fn sort(mut self, value: crate::datadogV2::model::MetricFilteringEntrySort) -> Self {
        self.sort = Some(value);
        self
    }
}

/// ListServerFilteringRulesOptionalParams is a struct for passing parameters to the method [`MetricsFilteringAPI::list_server_filtering_rules`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListServerFilteringRulesOptionalParams {
    /// Sort by `modified_at` or `name`. Prefix with `-` for descending order. Defaults to `-modified_at`, with the most recently modified rules first. Ties are ordered by name (by most recent `modified_at` when sorting by name), then by rule ID and type.
    pub sort: Option<crate::datadogV2::model::MetricFilteringRuleSort>,
    /// Offset of the first rule to return, in sort order.
    pub page_offset: Option<i64>,
    /// Maximum number of rules to return. The default holds every rule of an organization.
    pub page_limit: Option<i64>,
}

impl ListServerFilteringRulesOptionalParams {
    /// Sort by `modified_at` or `name`. Prefix with `-` for descending order. Defaults to `-modified_at`, with the most recently modified rules first. Ties are ordered by name (by most recent `modified_at` when sorting by name), then by rule ID and type.
    pub fn sort(mut self, value: crate::datadogV2::model::MetricFilteringRuleSort) -> Self {
        self.sort = Some(value);
        self
    }
    /// Offset of the first rule to return, in sort order.
    pub fn page_offset(mut self, value: i64) -> Self {
        self.page_offset = Some(value);
        self
    }
    /// Maximum number of rules to return. The default holds every rule of an organization.
    pub fn page_limit(mut self, value: i64) -> Self {
        self.page_limit = Some(value);
        self
    }
}

/// CreateAgentFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::create_agent_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateAgentFilteringRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateServerFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::create_server_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateServerFilteringRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteAgentFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::delete_agent_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteAgentFilteringRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteServerFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::delete_server_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteServerFilteringRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetAgentFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::get_agent_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetAgentFilteringRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetServerFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::get_server_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetServerFilteringRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListAgentFilteringEntriesError is a struct for typed errors of method [`MetricsFilteringAPI::list_agent_filtering_entries`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListAgentFilteringEntriesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListAgentFilteringRulesError is a struct for typed errors of method [`MetricsFilteringAPI::list_agent_filtering_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListAgentFilteringRulesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListFilteringRulesError is a struct for typed errors of method [`MetricsFilteringAPI::list_filtering_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListFilteringRulesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListServerFilteringEntriesError is a struct for typed errors of method [`MetricsFilteringAPI::list_server_filtering_entries`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListServerFilteringEntriesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListServerFilteringRulesError is a struct for typed errors of method [`MetricsFilteringAPI::list_server_filtering_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListServerFilteringRulesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateAgentFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::update_agent_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateAgentFilteringRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateAgentFilteringRuleEntriesError is a struct for typed errors of method [`MetricsFilteringAPI::update_agent_filtering_rule_entries`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateAgentFilteringRuleEntriesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateServerFilteringRuleError is a struct for typed errors of method [`MetricsFilteringAPI::update_server_filtering_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateServerFilteringRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateServerFilteringRuleEntriesError is a struct for typed errors of method [`MetricsFilteringAPI::update_server_filtering_rule_entries`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateServerFilteringRuleEntriesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Manage Agent and Server metric filtering rules, which drop unwanted metrics at the Datadog Agent
/// or during server-side ingestion, and inspect their filtered metric entries.
#[derive(Debug, Clone)]
pub struct MetricsFilteringAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for MetricsFilteringAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl MetricsFilteringAPI {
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

    /// Create one Agent filtering rule. Prefix (`metric_agent_filtering_prefixes`) and except-prefix (`metric_agent_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_agent_filtering_metric_names`, `metric_agent_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn create_agent_filtering_rule(
        &self,
        body: crate::datadogV2::model::MetricAgentFilteringRuleCreateRequest,
    ) -> Result<
        crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse,
        datadog::Error<CreateAgentFilteringRuleError>,
    > {
        match self.create_agent_filtering_rule_with_http_info(body).await {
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

    /// Create one Agent filtering rule. Prefix (`metric_agent_filtering_prefixes`) and except-prefix (`metric_agent_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_agent_filtering_metric_names`, `metric_agent_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn create_agent_filtering_rule_with_http_info(
        &self,
        body: crate::datadogV2::model::MetricAgentFilteringRuleCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse>,
        datadog::Error<CreateAgentFilteringRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_agent_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_agent_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/agent-filtering-rules",
            local_configuration.get_operation_host(local_operation_id)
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
            match serde_json::from_str::<
                crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse,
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
            let local_entity: Option<CreateAgentFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create one Server filtering rule. Prefix (`metric_server_filtering_prefixes`) and except-prefix (`metric_server_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_server_filtering_metric_names`, `metric_server_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn create_server_filtering_rule(
        &self,
        body: crate::datadogV2::model::MetricServerFilteringRuleCreateRequest,
    ) -> Result<
        crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
        datadog::Error<CreateServerFilteringRuleError>,
    > {
        match self.create_server_filtering_rule_with_http_info(body).await {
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

    /// Create one Server filtering rule. Prefix (`metric_server_filtering_prefixes`) and except-prefix (`metric_server_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_server_filtering_metric_names`, `metric_server_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn create_server_filtering_rule_with_http_info(
        &self,
        body: crate::datadogV2::model::MetricServerFilteringRuleCreateRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
        >,
        datadog::Error<CreateServerFilteringRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_server_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_server_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/server-filtering-rules",
            local_configuration.get_operation_host(local_operation_id)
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
            match serde_json::from_str::<
                crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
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
            let local_entity: Option<CreateServerFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one Agent filtering rule.
    pub async fn delete_agent_filtering_rule(
        &self,
        id: String,
    ) -> Result<(), datadog::Error<DeleteAgentFilteringRuleError>> {
        match self.delete_agent_filtering_rule_with_http_info(id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete one Agent filtering rule.
    pub async fn delete_agent_filtering_rule_with_http_info(
        &self,
        id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteAgentFilteringRuleError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_agent_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_agent_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/agent-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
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
            let local_entity: Option<DeleteAgentFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete one Server filtering rule.
    pub async fn delete_server_filtering_rule(
        &self,
        id: String,
    ) -> Result<(), datadog::Error<DeleteServerFilteringRuleError>> {
        match self.delete_server_filtering_rule_with_http_info(id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete one Server filtering rule.
    pub async fn delete_server_filtering_rule_with_http_info(
        &self,
        id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteServerFilteringRuleError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_server_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_server_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/server-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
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
            let local_entity: Option<DeleteServerFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get one Agent filtering rule: a page of its entries, with the rule in meta.
    pub async fn get_agent_filtering_rule(
        &self,
        id: String,
        params: GetAgentFilteringRuleOptionalParams,
    ) -> Result<
        crate::datadogV2::model::MetricAgentFilteringRuleResponse,
        datadog::Error<GetAgentFilteringRuleError>,
    > {
        match self
            .get_agent_filtering_rule_with_http_info(id, params)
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

    /// Get one Agent filtering rule: a page of its entries, with the rule in meta.
    pub async fn get_agent_filtering_rule_with_http_info(
        &self,
        id: String,
        params: GetAgentFilteringRuleOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricAgentFilteringRuleResponse>,
        datadog::Error<GetAgentFilteringRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_agent_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_agent_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_offset = params.page_offset;
        let page_limit = params.page_limit;
        let filter_search = params.filter_search;
        let filter_type = params.filter_type;
        let sort = params.sort;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/agent-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_search {
            local_req_builder =
                local_req_builder.query(&[("filter[search]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_type {
            local_req_builder =
                local_req_builder.query(&[("filter[type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::MetricAgentFilteringRuleResponse>(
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
            let local_entity: Option<GetAgentFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get one Server filtering rule: a page of its entries, with the rule in meta.
    pub async fn get_server_filtering_rule(
        &self,
        id: String,
        params: GetServerFilteringRuleOptionalParams,
    ) -> Result<
        crate::datadogV2::model::MetricServerFilteringRuleResponse,
        datadog::Error<GetServerFilteringRuleError>,
    > {
        match self
            .get_server_filtering_rule_with_http_info(id, params)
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

    /// Get one Server filtering rule: a page of its entries, with the rule in meta.
    pub async fn get_server_filtering_rule_with_http_info(
        &self,
        id: String,
        params: GetServerFilteringRuleOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricServerFilteringRuleResponse>,
        datadog::Error<GetServerFilteringRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_server_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_server_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_offset = params.page_offset;
        let page_limit = params.page_limit;
        let filter_search = params.filter_search;
        let filter_type = params.filter_type;
        let sort = params.sort;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/server-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_search {
            local_req_builder =
                local_req_builder.query(&[("filter[search]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_type {
            local_req_builder =
                local_req_builder.query(&[("filter[type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::MetricServerFilteringRuleResponse>(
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
            let local_entity: Option<GetServerFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the entries of every Agent rule, with the rules attached to each.
    pub async fn list_agent_filtering_entries(
        &self,
        params: ListAgentFilteringEntriesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::MetricAgentFilteringEntryListResponse,
        datadog::Error<ListAgentFilteringEntriesError>,
    > {
        match self
            .list_agent_filtering_entries_with_http_info(params)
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

    /// List the entries of every Agent rule, with the rules attached to each.
    pub async fn list_agent_filtering_entries_with_http_info(
        &self,
        params: ListAgentFilteringEntriesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricAgentFilteringEntryListResponse>,
        datadog::Error<ListAgentFilteringEntriesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_agent_filtering_entries";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_agent_filtering_entries' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_offset = params.page_offset;
        let page_limit = params.page_limit;
        let filter_search = params.filter_search;
        let filter_type = params.filter_type;
        let sort = params.sort;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/agent-filtering-entries",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_search {
            local_req_builder =
                local_req_builder.query(&[("filter[search]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_type {
            local_req_builder =
                local_req_builder.query(&[("filter[type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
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
                crate::datadogV2::model::MetricAgentFilteringEntryListResponse,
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
            let local_entity: Option<ListAgentFilteringEntriesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List Agent filtering rule summaries, sorted then paginated.
    pub async fn list_agent_filtering_rules(
        &self,
        params: ListAgentFilteringRulesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::MetricAgentFilteringRuleListResponse,
        datadog::Error<ListAgentFilteringRulesError>,
    > {
        match self.list_agent_filtering_rules_with_http_info(params).await {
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

    /// List Agent filtering rule summaries, sorted then paginated.
    pub async fn list_agent_filtering_rules_with_http_info(
        &self,
        params: ListAgentFilteringRulesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricAgentFilteringRuleListResponse>,
        datadog::Error<ListAgentFilteringRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_agent_filtering_rules";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_agent_filtering_rules' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let sort = params.sort;
        let page_offset = params.page_offset;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/agent-filtering-rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::MetricAgentFilteringRuleListResponse,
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
            let local_entity: Option<ListAgentFilteringRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List Agent and Server filtering rule summaries together, as one list sorted then paginated as a whole. Agent and Server rules are not grouped by kind.
    pub async fn list_filtering_rules(
        &self,
        params: ListFilteringRulesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::MetricFilteringRuleListResponse,
        datadog::Error<ListFilteringRulesError>,
    > {
        match self.list_filtering_rules_with_http_info(params).await {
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

    /// List Agent and Server filtering rule summaries together, as one list sorted then paginated as a whole. Agent and Server rules are not grouped by kind.
    pub async fn list_filtering_rules_with_http_info(
        &self,
        params: ListFilteringRulesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricFilteringRuleListResponse>,
        datadog::Error<ListFilteringRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_filtering_rules";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_filtering_rules' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let sort = params.sort;
        let page_offset = params.page_offset;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/filtering-rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::MetricFilteringRuleListResponse>(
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
            let local_entity: Option<ListFilteringRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the entries of every Server rule, with the rules attached to each.
    pub async fn list_server_filtering_entries(
        &self,
        params: ListServerFilteringEntriesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::MetricServerFilteringEntryListResponse,
        datadog::Error<ListServerFilteringEntriesError>,
    > {
        match self
            .list_server_filtering_entries_with_http_info(params)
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

    /// List the entries of every Server rule, with the rules attached to each.
    pub async fn list_server_filtering_entries_with_http_info(
        &self,
        params: ListServerFilteringEntriesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricServerFilteringEntryListResponse>,
        datadog::Error<ListServerFilteringEntriesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_server_filtering_entries";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_server_filtering_entries' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_offset = params.page_offset;
        let page_limit = params.page_limit;
        let filter_search = params.filter_search;
        let filter_type = params.filter_type;
        let sort = params.sort;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/server-filtering-entries",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_search {
            local_req_builder =
                local_req_builder.query(&[("filter[search]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_type {
            local_req_builder =
                local_req_builder.query(&[("filter[type]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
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
                crate::datadogV2::model::MetricServerFilteringEntryListResponse,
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
            let local_entity: Option<ListServerFilteringEntriesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List Server filtering rule summaries, sorted then paginated.
    pub async fn list_server_filtering_rules(
        &self,
        params: ListServerFilteringRulesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::MetricServerFilteringRuleListResponse,
        datadog::Error<ListServerFilteringRulesError>,
    > {
        match self
            .list_server_filtering_rules_with_http_info(params)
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

    /// List Server filtering rule summaries, sorted then paginated.
    pub async fn list_server_filtering_rules_with_http_info(
        &self,
        params: ListServerFilteringRulesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricServerFilteringRuleListResponse>,
        datadog::Error<ListServerFilteringRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_server_filtering_rules";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_server_filtering_rules' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let sort = params.sort;
        let page_offset = params.page_offset;
        let page_limit = params.page_limit;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/server-filtering-rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_offset {
            local_req_builder =
                local_req_builder.query(&[("page[offset]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::MetricServerFilteringRuleListResponse,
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
            let local_entity: Option<ListServerFilteringRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Rename one Agent filtering rule, add or remove entries. Prefix (`metric_agent_filtering_prefixes`) and except-prefix (`metric_agent_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed on writes. Exact metric name entries (`metric_agent_filtering_metric_names`, `metric_agent_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_agent_filtering_rule(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricAgentFilteringRuleUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse,
        datadog::Error<UpdateAgentFilteringRuleError>,
    > {
        match self
            .update_agent_filtering_rule_with_http_info(id, body)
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

    /// Rename one Agent filtering rule, add or remove entries. Prefix (`metric_agent_filtering_prefixes`) and except-prefix (`metric_agent_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed on writes. Exact metric name entries (`metric_agent_filtering_metric_names`, `metric_agent_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_agent_filtering_rule_with_http_info(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricAgentFilteringRuleUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse>,
        datadog::Error<UpdateAgentFilteringRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_agent_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_agent_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/agent-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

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
            match serde_json::from_str::<
                crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse,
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
            let local_entity: Option<UpdateAgentFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Replace the whole entry set of one Agent filtering rule. The name is kept when omitted. Prefix (`metric_agent_filtering_prefixes`) and except-prefix (`metric_agent_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_agent_filtering_metric_names`, `metric_agent_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_agent_filtering_rule_entries(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricAgentFilteringRuleReplaceRequest,
    ) -> Result<
        crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse,
        datadog::Error<UpdateAgentFilteringRuleEntriesError>,
    > {
        match self
            .update_agent_filtering_rule_entries_with_http_info(id, body)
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

    /// Replace the whole entry set of one Agent filtering rule. The name is kept when omitted. Prefix (`metric_agent_filtering_prefixes`) and except-prefix (`metric_agent_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_agent_filtering_metric_names`, `metric_agent_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_agent_filtering_rule_entries_with_http_info(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricAgentFilteringRuleReplaceRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse>,
        datadog::Error<UpdateAgentFilteringRuleEntriesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_agent_filtering_rule_entries";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_agent_filtering_rule_entries' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/agent-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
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
            match serde_json::from_str::<
                crate::datadogV2::model::MetricAgentFilteringRuleMutationResponse,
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
            let local_entity: Option<UpdateAgentFilteringRuleEntriesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Rename one Server filtering rule, add or remove entries. Prefix (`metric_server_filtering_prefixes`) and except-prefix (`metric_server_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed on writes. Exact metric name entries (`metric_server_filtering_metric_names`, `metric_server_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_server_filtering_rule(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricServerFilteringRuleUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
        datadog::Error<UpdateServerFilteringRuleError>,
    > {
        match self
            .update_server_filtering_rule_with_http_info(id, body)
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

    /// Rename one Server filtering rule, add or remove entries. Prefix (`metric_server_filtering_prefixes`) and except-prefix (`metric_server_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed on writes. Exact metric name entries (`metric_server_filtering_metric_names`, `metric_server_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_server_filtering_rule_with_http_info(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricServerFilteringRuleUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
        >,
        datadog::Error<UpdateServerFilteringRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_server_filtering_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_server_filtering_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/server-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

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
            match serde_json::from_str::<
                crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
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
            let local_entity: Option<UpdateServerFilteringRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Replace the whole entry set of one Server filtering rule. The name is kept when omitted. Prefix (`metric_server_filtering_prefixes`) and except-prefix (`metric_server_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_server_filtering_metric_names`, `metric_server_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_server_filtering_rule_entries(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricServerFilteringRuleReplaceRequest,
    ) -> Result<
        crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
        datadog::Error<UpdateServerFilteringRuleEntriesError>,
    > {
        match self
            .update_server_filtering_rule_entries_with_http_info(id, body)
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

    /// Replace the whole entry set of one Server filtering rule. The name is kept when omitted. Prefix (`metric_server_filtering_prefixes`) and except-prefix (`metric_server_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed. Exact metric name entries (`metric_server_filtering_metric_names`, `metric_server_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    pub async fn update_server_filtering_rule_entries_with_http_info(
        &self,
        id: String,
        body: crate::datadogV2::model::MetricServerFilteringRuleReplaceRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
        >,
        datadog::Error<UpdateServerFilteringRuleEntriesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_server_filtering_rule_entries";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_server_filtering_rule_entries' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/metrics/server-filtering-rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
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
            match serde_json::from_str::<
                crate::datadogV2::model::MetricServerFilteringRuleMutationResponse,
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
            let local_entity: Option<UpdateServerFilteringRuleEntriesError> =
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
