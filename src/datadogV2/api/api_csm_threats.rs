// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use async_stream::try_stream;
use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use futures_core::stream::Stream;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// DeleteCSMThreatsAgentRuleOptionalParams is a struct for passing parameters to the method [`CSMThreatsAPI::delete_csm_threats_agent_rule`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct DeleteCSMThreatsAgentRuleOptionalParams {
    /// Deprecated and ignored. The rule is deleted from every policy that contains it.
    pub policy_id: Option<String>,
}

impl DeleteCSMThreatsAgentRuleOptionalParams {
    /// Deprecated and ignored. The rule is deleted from every policy that contains it.
    pub fn policy_id(mut self, value: String) -> Self {
        self.policy_id = Some(value);
        self
    }
}

/// DownloadCSMThreatsPolicyOptionalParams is a struct for passing parameters to the method [`CSMThreatsAPI::download_csm_threats_policy`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct DownloadCSMThreatsPolicyOptionalParams {
    /// The IDs of the policies to download. Repeat the parameter to download several policies.
    /// Without it, the `CWS_CUSTOM-canary` policy (or, if it does not exist, the legacy custom policy) and the
    /// Datadog-managed policies are downloaded.
    /// An unknown policy ID returns a `404` error.
    pub policy_ids: Option<Vec<String>>,
}

impl DownloadCSMThreatsPolicyOptionalParams {
    /// The IDs of the policies to download. Repeat the parameter to download several policies.
    /// Without it, the `CWS_CUSTOM-canary` policy (or, if it does not exist, the legacy custom policy) and the
    /// Datadog-managed policies are downloaded.
    /// An unknown policy ID returns a `404` error.
    pub fn policy_ids(mut self, value: Vec<String>) -> Self {
        self.policy_ids = Some(value);
        self
    }
}

/// GetCSMThreatsAgentRuleOptionalParams is a struct for passing parameters to the method [`CSMThreatsAPI::get_csm_threats_agent_rule`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetCSMThreatsAgentRuleOptionalParams {
    /// The ID of the Agent policy
    pub policy_id: Option<String>,
}

impl GetCSMThreatsAgentRuleOptionalParams {
    /// The ID of the Agent policy
    pub fn policy_id(mut self, value: String) -> Self {
        self.policy_id = Some(value);
        self
    }
}

/// ListCSMThreatsAgentPoliciesOptionalParams is a struct for passing parameters to the method [`CSMThreatsAPI::list_csm_threats_agent_policies`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListCSMThreatsAgentPoliciesOptionalParams {
    /// A search query to filter the Agent policies: free text, `attribute:value` terms such as `enabled:true`
    /// (negated with `-`, several values with `attribute:(a OR b)`), or both.
    /// Supported attributes are `enabled`, `datadogManaged`, `policyId`, `name`, `creator`, `policyType`, and
    /// `automatedResponse`.
    /// An unknown attribute or an invalid value returns a `400` error.
    pub query: Option<String>,
}

impl ListCSMThreatsAgentPoliciesOptionalParams {
    /// A search query to filter the Agent policies: free text, `attribute:value` terms such as `enabled:true`
    /// (negated with `-`, several values with `attribute:(a OR b)`), or both.
    /// Supported attributes are `enabled`, `datadogManaged`, `policyId`, `name`, `creator`, `policyType`, and
    /// `automatedResponse`.
    /// An unknown attribute or an invalid value returns a `400` error.
    pub fn query(mut self, value: String) -> Self {
        self.query = Some(value);
        self
    }
}

/// ListCSMThreatsAgentRulesOptionalParams is a struct for passing parameters to the method [`CSMThreatsAPI::list_csm_threats_agent_rules`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListCSMThreatsAgentRulesOptionalParams {
    /// The ID of the Agent policy
    pub policy_id: Option<String>,
    /// A search query to filter the Agent rules: free text, `attribute:value` terms such as `name:my_agent_rule`
    /// (negated with `-`, several values with `attribute:(a OR b)`), or both.
    /// Supported attributes are `agentRuleId`, `name`, `description`, `category`, `defaultRule`, `automatedResponse`,
    /// `agentPlatform`, `policyName`, `policyId`, `creator`, `tag`, `tactic`, and `technique`.
    /// An unknown attribute or an invalid value returns a `400` error.
    pub query: Option<String>,
}

impl ListCSMThreatsAgentRulesOptionalParams {
    /// The ID of the Agent policy
    pub fn policy_id(mut self, value: String) -> Self {
        self.policy_id = Some(value);
        self
    }
    /// A search query to filter the Agent rules: free text, `attribute:value` terms such as `name:my_agent_rule`
    /// (negated with `-`, several values with `attribute:(a OR b)`), or both.
    /// Supported attributes are `agentRuleId`, `name`, `description`, `category`, `defaultRule`, `automatedResponse`,
    /// `agentPlatform`, `policyName`, `policyId`, `creator`, `tag`, `tactic`, and `technique`.
    /// An unknown attribute or an invalid value returns a `400` error.
    pub fn query(mut self, value: String) -> Self {
        self.query = Some(value);
        self
    }
}

/// SearchCSMThreatsAgentEventsOptionalParams is a struct for passing parameters to the method [`CSMThreatsAPI::search_csm_threats_agent_events`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct SearchCSMThreatsAgentEventsOptionalParams {
    pub body: Option<crate::datadogV2::model::CSMThreatsAgentEventsSearchRequest>,
}

impl SearchCSMThreatsAgentEventsOptionalParams {
    pub fn body(
        mut self,
        value: crate::datadogV2::model::CSMThreatsAgentEventsSearchRequest,
    ) -> Self {
        self.body = Some(value);
        self
    }
}

/// UpdateCSMThreatsAgentRuleOptionalParams is a struct for passing parameters to the method [`CSMThreatsAPI::update_csm_threats_agent_rule`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct UpdateCSMThreatsAgentRuleOptionalParams {
    /// Deprecated and ignored. To choose the policies to update, set the `policy_id`, `monitoring`, or `disabled` attributes of the request body instead.
    pub policy_id: Option<String>,
}

impl UpdateCSMThreatsAgentRuleOptionalParams {
    /// Deprecated and ignored. To choose the policies to update, set the `policy_id`, `monitoring`, or `disabled` attributes of the request body instead.
    pub fn policy_id(mut self, value: String) -> Self {
        self.policy_id = Some(value);
        self
    }
}

/// CreateCSMThreatsAgentPolicyError is a struct for typed errors of method [`CSMThreatsAPI::create_csm_threats_agent_policy`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateCSMThreatsAgentPolicyError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateCSMThreatsAgentRuleError is a struct for typed errors of method [`CSMThreatsAPI::create_csm_threats_agent_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateCSMThreatsAgentRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteCSMThreatsAgentPolicyError is a struct for typed errors of method [`CSMThreatsAPI::delete_csm_threats_agent_policy`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteCSMThreatsAgentPolicyError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteCSMThreatsAgentRuleError is a struct for typed errors of method [`CSMThreatsAPI::delete_csm_threats_agent_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteCSMThreatsAgentRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DownloadCSMThreatsPolicyError is a struct for typed errors of method [`CSMThreatsAPI::download_csm_threats_policy`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DownloadCSMThreatsPolicyError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetCSMThreatsAgentPolicyError is a struct for typed errors of method [`CSMThreatsAPI::get_csm_threats_agent_policy`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetCSMThreatsAgentPolicyError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetCSMThreatsAgentRuleError is a struct for typed errors of method [`CSMThreatsAPI::get_csm_threats_agent_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetCSMThreatsAgentRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListCSMThreatsAgentPoliciesError is a struct for typed errors of method [`CSMThreatsAPI::list_csm_threats_agent_policies`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListCSMThreatsAgentPoliciesError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListCSMThreatsAgentRulesError is a struct for typed errors of method [`CSMThreatsAPI::list_csm_threats_agent_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListCSMThreatsAgentRulesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// SearchCSMThreatsAgentEventsError is a struct for typed errors of method [`CSMThreatsAPI::search_csm_threats_agent_events`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SearchCSMThreatsAgentEventsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateCSMThreatsAgentPolicyError is a struct for typed errors of method [`CSMThreatsAPI::update_csm_threats_agent_policy`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateCSMThreatsAgentPolicyError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateCSMThreatsAgentRuleError is a struct for typed errors of method [`CSMThreatsAPI::update_csm_threats_agent_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateCSMThreatsAgentRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Workload Protection monitors file, network, and process activity across your environment to detect real-time threats to your infrastructure. See [Workload Protection](<https://docs.datadoghq.com/security/workload_protection/>) for more information on setting up Workload Protection.
///
/// **Note**: The `/api/v2/security_monitoring/cloud_workload_security` endpoints are deprecated. Use the `/api/v2/remote_config/products/cws` endpoints on all sites, including US1-FED.
#[derive(Debug, Clone)]
pub struct CSMThreatsAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for CSMThreatsAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl CSMThreatsAPI {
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

    /// Create a new Workload Protection policy with the given parameters.
    ///
    /// The policy name must be unique: a name already used by another policy returns a `400` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    pub async fn create_csm_threats_agent_policy(
        &self,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyCreateRequest,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse,
        datadog::Error<CreateCSMThreatsAgentPolicyError>,
    > {
        match self
            .create_csm_threats_agent_policy_with_http_info(body)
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

    /// Create a new Workload Protection policy with the given parameters.
    ///
    /// The policy name must be unique: a name already used by another policy returns a `400` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    pub async fn create_csm_threats_agent_policy_with_http_info(
        &self,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse>,
        datadog::Error<CreateCSMThreatsAgentPolicyError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_csm_threats_agent_policy";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/policy",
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
                crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse,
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
            let local_entity: Option<CreateCSMThreatsAgentPolicyError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create a new Workload Protection agent rule with the given parameters.
    ///
    /// The `expression` attribute is written in the Security Agent Expression Language (SECL),
    /// for example `exec.file.name == "sh"`. See [Agent expressions](<https://docs.datadoghq.com/security/workload_protection/agent_expressions/>)
    /// for the syntax and the list of available event types and fields.
    ///
    /// If `policy_id` is not set, the rule is added to the `CWS_CUSTOM-canary` policy. This policy is created if it does not exist yet.
    /// To add the rule to another policy, set `policy_id` to the ID of that policy, as returned by `ListCSMThreatsAgentPolicies`.
    /// An unknown `policy_id` returns a `404` error. Instead of `policy_id`, `monitoring` and `disabled` can list the
    /// policies
    /// where the rule is enabled or disabled; they cannot be combined with `policy_id`.
    /// Without `monitoring` or `disabled`, the rule is created disabled unless `enabled` is `true`, or `enabled` is
    /// not set and the rule has a `kill` or `network_filter` action that is not disabled.
    /// With them, the rule is enabled in the `monitoring` policies even when `enabled` is not set;
    /// set `enabled` to `false` to create the rule disabled in every listed policy.
    ///
    /// The rule name must be unique: a name already used by another rule returns a `400` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    ///
    /// To add `kill` or `network_filter` actions, you need the `security_monitoring_cws_agent_rules_actions` permission.
    /// Without it, a request that contains these actions returns a `403` error, even if the actions are disabled.
    pub async fn create_csm_threats_agent_rule(
        &self,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentRuleCreateRequest,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse,
        datadog::Error<CreateCSMThreatsAgentRuleError>,
    > {
        match self
            .create_csm_threats_agent_rule_with_http_info(body)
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

    /// Create a new Workload Protection agent rule with the given parameters.
    ///
    /// The `expression` attribute is written in the Security Agent Expression Language (SECL),
    /// for example `exec.file.name == "sh"`. See [Agent expressions](<https://docs.datadoghq.com/security/workload_protection/agent_expressions/>)
    /// for the syntax and the list of available event types and fields.
    ///
    /// If `policy_id` is not set, the rule is added to the `CWS_CUSTOM-canary` policy. This policy is created if it does not exist yet.
    /// To add the rule to another policy, set `policy_id` to the ID of that policy, as returned by `ListCSMThreatsAgentPolicies`.
    /// An unknown `policy_id` returns a `404` error. Instead of `policy_id`, `monitoring` and `disabled` can list the
    /// policies
    /// where the rule is enabled or disabled; they cannot be combined with `policy_id`.
    /// Without `monitoring` or `disabled`, the rule is created disabled unless `enabled` is `true`, or `enabled` is
    /// not set and the rule has a `kill` or `network_filter` action that is not disabled.
    /// With them, the rule is enabled in the `monitoring` policies even when `enabled` is not set;
    /// set `enabled` to `false` to create the rule disabled in every listed policy.
    ///
    /// The rule name must be unique: a name already used by another rule returns a `400` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    ///
    /// To add `kill` or `network_filter` actions, you need the `security_monitoring_cws_agent_rules_actions` permission.
    /// Without it, a request that contains these actions returns a `403` error, even if the actions are disabled.
    pub async fn create_csm_threats_agent_rule_with_http_info(
        &self,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentRuleCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse>,
        datadog::Error<CreateCSMThreatsAgentRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_csm_threats_agent_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/agent_rules",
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
                crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse,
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
            let local_entity: Option<CreateCSMThreatsAgentRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a specific Workload Protection policy.
    ///
    /// Datadog-managed policies cannot be deleted: the request returns a `400` error. This action cannot be undone.
    /// While a deployment impacting the policy is ongoing, the request returns a `423` error.
    pub async fn delete_csm_threats_agent_policy(
        &self,
        policy_id: String,
    ) -> Result<(), datadog::Error<DeleteCSMThreatsAgentPolicyError>> {
        match self
            .delete_csm_threats_agent_policy_with_http_info(policy_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a specific Workload Protection policy.
    ///
    /// Datadog-managed policies cannot be deleted: the request returns a `400` error. This action cannot be undone.
    /// While a deployment impacting the policy is ongoing, the request returns a `423` error.
    pub async fn delete_csm_threats_agent_policy_with_http_info(
        &self,
        policy_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteCSMThreatsAgentPolicyError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_csm_threats_agent_policy";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/policy/{policy_id}",
            local_configuration.get_operation_host(local_operation_id),
            policy_id = datadog::urlencode(policy_id)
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
            let local_entity: Option<DeleteCSMThreatsAgentPolicyError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a specific Workload Protection agent rule.
    ///
    /// The rule is removed from every policy that contains it. Datadog-managed rules cannot be deleted: the request
    /// returns a `400` error.
    /// This action cannot be undone.
    pub async fn delete_csm_threats_agent_rule(
        &self,
        agent_rule_id: String,
        params: DeleteCSMThreatsAgentRuleOptionalParams,
    ) -> Result<(), datadog::Error<DeleteCSMThreatsAgentRuleError>> {
        match self
            .delete_csm_threats_agent_rule_with_http_info(agent_rule_id, params)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a specific Workload Protection agent rule.
    ///
    /// The rule is removed from every policy that contains it. Datadog-managed rules cannot be deleted: the request
    /// returns a `400` error.
    /// This action cannot be undone.
    pub async fn delete_csm_threats_agent_rule_with_http_info(
        &self,
        agent_rule_id: String,
        params: DeleteCSMThreatsAgentRuleOptionalParams,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteCSMThreatsAgentRuleError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_csm_threats_agent_rule";

        // unbox and build optional parameters
        let policy_id = params.policy_id;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/agent_rules/{agent_rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            agent_rule_id = datadog::urlencode(agent_rule_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        if let Some(ref local_query_param) = policy_id {
            local_req_builder =
                local_req_builder.query(&[("policy_id", &local_query_param.to_string())]);
        };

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
            let local_entity: Option<DeleteCSMThreatsAgentRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// The download endpoint generates Workload Protection policy files from your currently active
    /// Workload Protection agent rules, and downloads them as a ZIP archive of `.policy` files. These files can then be
    /// deployed to
    /// your agents to update the policy running in your environment.
    ///
    /// Set `policy_ids` to choose the policies to download.
    pub async fn download_csm_threats_policy(
        &self,
        params: DownloadCSMThreatsPolicyOptionalParams,
    ) -> Result<Vec<u8>, datadog::Error<DownloadCSMThreatsPolicyError>> {
        match self
            .download_csm_threats_policy_with_http_info(params)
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

    /// The download endpoint generates Workload Protection policy files from your currently active
    /// Workload Protection agent rules, and downloads them as a ZIP archive of `.policy` files. These files can then be
    /// deployed to
    /// your agents to update the policy running in your environment.
    ///
    /// Set `policy_ids` to choose the policies to download.
    pub async fn download_csm_threats_policy_with_http_info(
        &self,
        params: DownloadCSMThreatsPolicyOptionalParams,
    ) -> Result<datadog::ResponseContent<Vec<u8>>, datadog::Error<DownloadCSMThreatsPolicyError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.download_csm_threats_policy";

        // unbox and build optional parameters
        let policy_ids = params.policy_ids;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/policy/download",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local) = policy_ids {
            for param in local {
                local_req_builder = local_req_builder.query(&[("policy_ids", &param.to_string())]);
            }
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
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content.clone(),
                entity: Some(local_content.into_bytes()),
            })
        } else {
            let local_entity: Option<DownloadCSMThreatsPolicyError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the details of a specific Workload Protection policy.
    pub async fn get_csm_threats_agent_policy(
        &self,
        policy_id: String,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse,
        datadog::Error<GetCSMThreatsAgentPolicyError>,
    > {
        match self
            .get_csm_threats_agent_policy_with_http_info(policy_id)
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

    /// Get the details of a specific Workload Protection policy.
    pub async fn get_csm_threats_agent_policy_with_http_info(
        &self,
        policy_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse>,
        datadog::Error<GetCSMThreatsAgentPolicyError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_csm_threats_agent_policy";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/policy/{policy_id}",
            local_configuration.get_operation_host(local_operation_id),
            policy_id = datadog::urlencode(policy_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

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
                crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse,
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
            let local_entity: Option<GetCSMThreatsAgentPolicyError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the details of a specific Workload Protection agent rule.
    pub async fn get_csm_threats_agent_rule(
        &self,
        agent_rule_id: String,
        params: GetCSMThreatsAgentRuleOptionalParams,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse,
        datadog::Error<GetCSMThreatsAgentRuleError>,
    > {
        match self
            .get_csm_threats_agent_rule_with_http_info(agent_rule_id, params)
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

    /// Get the details of a specific Workload Protection agent rule.
    pub async fn get_csm_threats_agent_rule_with_http_info(
        &self,
        agent_rule_id: String,
        params: GetCSMThreatsAgentRuleOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse>,
        datadog::Error<GetCSMThreatsAgentRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_csm_threats_agent_rule";

        // unbox and build optional parameters
        let policy_id = params.policy_id;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/agent_rules/{agent_rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            agent_rule_id = datadog::urlencode(agent_rule_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = policy_id {
            local_req_builder =
                local_req_builder.query(&[("policy_id", &local_query_param.to_string())]);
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
                crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse,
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
            let local_entity: Option<GetCSMThreatsAgentRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the list of Workload Protection policies.
    ///
    /// Set `query` to only return the policies that match a search query.
    pub async fn list_csm_threats_agent_policies(
        &self,
        params: ListCSMThreatsAgentPoliciesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentPoliciesListResponse,
        datadog::Error<ListCSMThreatsAgentPoliciesError>,
    > {
        match self
            .list_csm_threats_agent_policies_with_http_info(params)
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

    /// Get the list of Workload Protection policies.
    ///
    /// Set `query` to only return the policies that match a search query.
    pub async fn list_csm_threats_agent_policies_with_http_info(
        &self,
        params: ListCSMThreatsAgentPoliciesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::CloudWorkloadSecurityAgentPoliciesListResponse,
        >,
        datadog::Error<ListCSMThreatsAgentPoliciesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_csm_threats_agent_policies";

        // unbox and build optional parameters
        let query = params.query;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/policy",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = query {
            local_req_builder =
                local_req_builder.query(&[("query", &local_query_param.to_string())]);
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
                crate::datadogV2::model::CloudWorkloadSecurityAgentPoliciesListResponse,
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
            let local_entity: Option<ListCSMThreatsAgentPoliciesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the list of Workload Protection agent rules.
    ///
    /// Set `policy_id` to only return the rules of one policy. Without it, the rules of all policies are returned.
    /// An unknown `policy_id` returns a `404` error.
    /// Set `query` to only return the rules that match a search query.
    pub async fn list_csm_threats_agent_rules(
        &self,
        params: ListCSMThreatsAgentRulesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentRulesListResponse,
        datadog::Error<ListCSMThreatsAgentRulesError>,
    > {
        match self
            .list_csm_threats_agent_rules_with_http_info(params)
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

    /// Get the list of Workload Protection agent rules.
    ///
    /// Set `policy_id` to only return the rules of one policy. Without it, the rules of all policies are returned.
    /// An unknown `policy_id` returns a `404` error.
    /// Set `query` to only return the rules that match a search query.
    pub async fn list_csm_threats_agent_rules_with_http_info(
        &self,
        params: ListCSMThreatsAgentRulesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::CloudWorkloadSecurityAgentRulesListResponse,
        >,
        datadog::Error<ListCSMThreatsAgentRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_csm_threats_agent_rules";

        // unbox and build optional parameters
        let policy_id = params.policy_id;
        let query = params.query;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/agent_rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = policy_id {
            local_req_builder =
                local_req_builder.query(&[("policy_id", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = query {
            local_req_builder =
                local_req_builder.query(&[("query", &local_query_param.to_string())]);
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
                crate::datadogV2::model::CloudWorkloadSecurityAgentRulesListResponse,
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
            let local_entity: Option<ListCSMThreatsAgentRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Search the events sent by the Workload Protection agent, as shown in the Agent Events explorer.
    /// Results are paginated [similarly to logs][1]: pass `meta.page.after` from a response as `page.cursor`
    /// to get the next page.
    ///
    /// The query is always scoped to Workload Protection agent events. Internal agent events are excluded
    /// unless `filter.include_internal_events` is `true`. Results respect the caller's data access restrictions.
    ///
    /// [1]: <https://docs.datadoghq.com/logs/guide/collect-multiple-logs-with-pagination>
    pub async fn search_csm_threats_agent_events(
        &self,
        params: SearchCSMThreatsAgentEventsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::CSMThreatsAgentEventsResponse,
        datadog::Error<SearchCSMThreatsAgentEventsError>,
    > {
        match self
            .search_csm_threats_agent_events_with_http_info(params)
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

    pub fn search_csm_threats_agent_events_with_pagination(
        &self,
        mut params: SearchCSMThreatsAgentEventsOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::CSMThreatsAgentEvent,
            datadog::Error<SearchCSMThreatsAgentEventsError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i32 = 10;
            if params.body.is_none() {
                params.body = Some(crate::datadogV2::model::CSMThreatsAgentEventsSearchRequest::new());
            }
            if params.body.as_ref().unwrap().page.is_none() {
                params.body.as_mut().unwrap().page = Some(crate::datadogV2::model::CSMThreatsAgentEventsQueryPageOptions::new());
            }
            if params.body.as_ref().unwrap().page.as_ref().unwrap().limit.is_none() {
                params.body.as_mut().unwrap().page.as_mut().unwrap().limit = Some(page_size);
            } else {
                page_size = params.body.as_ref().unwrap().page.as_ref().unwrap().limit.unwrap().clone();
            }
            loop {
                let resp = self.search_csm_threats_agent_events(params.clone()).await?;
                let Some(data) = resp.data else { break };

                let r = data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(meta) = resp.meta else { break };
                let Some(page) = meta.page else { break };
                let Some(after) = page.after else { break };

                params.body.as_mut().unwrap().page.as_mut().unwrap().cursor = Some(after);
            }
        }
    }

    /// Search the events sent by the Workload Protection agent, as shown in the Agent Events explorer.
    /// Results are paginated [similarly to logs][1]: pass `meta.page.after` from a response as `page.cursor`
    /// to get the next page.
    ///
    /// The query is always scoped to Workload Protection agent events. Internal agent events are excluded
    /// unless `filter.include_internal_events` is `true`. Results respect the caller's data access restrictions.
    ///
    /// [1]: <https://docs.datadoghq.com/logs/guide/collect-multiple-logs-with-pagination>
    pub async fn search_csm_threats_agent_events_with_http_info(
        &self,
        params: SearchCSMThreatsAgentEventsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CSMThreatsAgentEventsResponse>,
        datadog::Error<SearchCSMThreatsAgentEventsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.search_csm_threats_agent_events";

        // unbox and build optional parameters
        let body = params.body;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security_monitoring/cloud_workload_security/agent_events/search",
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
            match serde_json::from_str::<crate::datadogV2::model::CSMThreatsAgentEventsResponse>(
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
            let local_entity: Option<SearchCSMThreatsAgentEventsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update a specific Workload Protection policy.
    /// Returns the policy object when the request is successful.
    ///
    /// Datadog-managed policies cannot be updated: the request returns a `400` error.
    /// The policy name must be unique: a name already used by another policy returns a `400` error.
    /// Use `rules` to change the status of rules in the policy. Making a rule `blocking` without the
    /// `security_monitoring_cws_agent_rules_actions` permission returns a `403` error.
    /// While a deployment impacting the policy is ongoing, the request returns a `423` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    pub async fn update_csm_threats_agent_policy(
        &self,
        policy_id: String,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse,
        datadog::Error<UpdateCSMThreatsAgentPolicyError>,
    > {
        match self
            .update_csm_threats_agent_policy_with_http_info(policy_id, body)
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

    /// Update a specific Workload Protection policy.
    /// Returns the policy object when the request is successful.
    ///
    /// Datadog-managed policies cannot be updated: the request returns a `400` error.
    /// The policy name must be unique: a name already used by another policy returns a `400` error.
    /// Use `rules` to change the status of rules in the policy. Making a rule `blocking` without the
    /// `security_monitoring_cws_agent_rules_actions` permission returns a `403` error.
    /// While a deployment impacting the policy is ongoing, the request returns a `423` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    pub async fn update_csm_threats_agent_policy_with_http_info(
        &self,
        policy_id: String,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse>,
        datadog::Error<UpdateCSMThreatsAgentPolicyError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_csm_threats_agent_policy";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/policy/{policy_id}",
            local_configuration.get_operation_host(local_operation_id),
            policy_id = datadog::urlencode(policy_id)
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
                crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyResponse,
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
            let local_entity: Option<UpdateCSMThreatsAgentPolicyError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update a specific Workload Protection Agent rule.
    /// Returns the agent rule object when the request is successful.
    ///
    /// The `expression` attribute is written in the Security Agent Expression Language (SECL).
    /// See [Agent expressions](<https://docs.datadoghq.com/security/workload_protection/agent_expressions/>) for the syntax.
    ///
    /// To add `kill` or `network_filter` actions, you need the `security_monitoring_cws_agent_rules_actions` permission.
    /// Without it, a request that contains these actions returns a `403` error, even if the actions are disabled.
    ///
    /// The request body `data.id` is required and must match the `agent_rule_id` path parameter, otherwise the request
    /// returns a `400` error.
    /// The `policy_id` attribute cannot be combined with `monitoring` or `disabled`.
    /// While a deployment impacting the rule's policies is ongoing, the request returns a `423` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    pub async fn update_csm_threats_agent_rule(
        &self,
        agent_rule_id: String,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentRuleUpdateRequest,
        params: UpdateCSMThreatsAgentRuleOptionalParams,
    ) -> Result<
        crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse,
        datadog::Error<UpdateCSMThreatsAgentRuleError>,
    > {
        match self
            .update_csm_threats_agent_rule_with_http_info(agent_rule_id, body, params)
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

    /// Update a specific Workload Protection Agent rule.
    /// Returns the agent rule object when the request is successful.
    ///
    /// The `expression` attribute is written in the Security Agent Expression Language (SECL).
    /// See [Agent expressions](<https://docs.datadoghq.com/security/workload_protection/agent_expressions/>) for the syntax.
    ///
    /// To add `kill` or `network_filter` actions, you need the `security_monitoring_cws_agent_rules_actions` permission.
    /// Without it, a request that contains these actions returns a `403` error, even if the actions are disabled.
    ///
    /// The request body `data.id` is required and must match the `agent_rule_id` path parameter, otherwise the request
    /// returns a `400` error.
    /// The `policy_id` attribute cannot be combined with `monitoring` or `disabled`.
    /// While a deployment impacting the rule's policies is ongoing, the request returns a `423` error.
    /// A `409` error means the policies were changed by another request at the same time; retry the request.
    pub async fn update_csm_threats_agent_rule_with_http_info(
        &self,
        agent_rule_id: String,
        body: crate::datadogV2::model::CloudWorkloadSecurityAgentRuleUpdateRequest,
        params: UpdateCSMThreatsAgentRuleOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse>,
        datadog::Error<UpdateCSMThreatsAgentRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_csm_threats_agent_rule";

        // unbox and build optional parameters
        let policy_id = params.policy_id;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/remote_config/products/cws/agent_rules/{agent_rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            agent_rule_id = datadog::urlencode(agent_rule_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        if let Some(ref local_query_param) = policy_id {
            local_req_builder =
                local_req_builder.query(&[("policy_id", &local_query_param.to_string())]);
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
            match serde_json::from_str::<
                crate::datadogV2::model::CloudWorkloadSecurityAgentRuleResponse,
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
            let local_entity: Option<UpdateCSMThreatsAgentRuleError> =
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
