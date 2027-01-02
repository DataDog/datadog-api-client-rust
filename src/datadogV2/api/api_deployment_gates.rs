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
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// ListDeploymentGateEvaluationsOptionalParams is a struct for passing parameters to the method [`DeploymentGatesAPI::list_deployment_gate_evaluations`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListDeploymentGateEvaluationsOptionalParams {
    /// Inclusive evaluation start time. Defaults to 24 hours before the request. Together with `filter[to]`, the window may span no more than 30 days.
    pub filter_from: Option<chrono::DateTime<chrono::Utc>>,
    /// Exclusive evaluation start time. Defaults to the request time. Must be after `filter[from]`; the window may span no more than 30 days.
    pub filter_to: Option<chrono::DateTime<chrono::Utc>>,
    /// Service values. Repeated or comma-separated values are combined with OR.
    pub filter_service: Option<Vec<String>>,
    /// Environment values. Repeated or comma-separated values are combined with OR.
    pub filter_env: Option<Vec<String>>,
    /// Gate identifier values. Repeated or comma-separated values are combined with OR.
    pub filter_identifier: Option<Vec<String>>,
    /// Gate outcomes. Repeated or comma-separated values are combined with OR.
    pub filter_status: Option<
        Vec<crate::datadogV2::model::DeploymentGatesEvaluationResultResponseAttributesGateStatus>,
    >,
    /// Gate-level dry-run state.
    pub filter_dry_run: Option<bool>,
    /// Gate evaluation UUID. No match returns an empty list.
    pub filter_evaluation_id: Option<uuid::Uuid>,
    /// Configured gate UUID. Just-in-time evaluations have no gate ID.
    pub filter_gate_id: Option<uuid::Uuid>,
    /// Deployment version values. Repeated or comma-separated values are combined with OR.
    pub filter_version: Option<Vec<String>>,
    /// Maximum evaluations returned.
    pub page_size: Option<i64>,
    /// Opaque cursor returned in `meta.page.next_cursor` by the previous page. Invalid cursors return 400.
    pub page_cursor: Option<String>,
}

impl ListDeploymentGateEvaluationsOptionalParams {
    /// Inclusive evaluation start time. Defaults to 24 hours before the request. Together with `filter[to]`, the window may span no more than 30 days.
    pub fn filter_from(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.filter_from = Some(value);
        self
    }
    /// Exclusive evaluation start time. Defaults to the request time. Must be after `filter[from]`; the window may span no more than 30 days.
    pub fn filter_to(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.filter_to = Some(value);
        self
    }
    /// Service values. Repeated or comma-separated values are combined with OR.
    pub fn filter_service(mut self, value: Vec<String>) -> Self {
        self.filter_service = Some(value);
        self
    }
    /// Environment values. Repeated or comma-separated values are combined with OR.
    pub fn filter_env(mut self, value: Vec<String>) -> Self {
        self.filter_env = Some(value);
        self
    }
    /// Gate identifier values. Repeated or comma-separated values are combined with OR.
    pub fn filter_identifier(mut self, value: Vec<String>) -> Self {
        self.filter_identifier = Some(value);
        self
    }
    /// Gate outcomes. Repeated or comma-separated values are combined with OR.
    pub fn filter_status(
        mut self,
        value: Vec<
            crate::datadogV2::model::DeploymentGatesEvaluationResultResponseAttributesGateStatus,
        >,
    ) -> Self {
        self.filter_status = Some(value);
        self
    }
    /// Gate-level dry-run state.
    pub fn filter_dry_run(mut self, value: bool) -> Self {
        self.filter_dry_run = Some(value);
        self
    }
    /// Gate evaluation UUID. No match returns an empty list.
    pub fn filter_evaluation_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_evaluation_id = Some(value);
        self
    }
    /// Configured gate UUID. Just-in-time evaluations have no gate ID.
    pub fn filter_gate_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_gate_id = Some(value);
        self
    }
    /// Deployment version values. Repeated or comma-separated values are combined with OR.
    pub fn filter_version(mut self, value: Vec<String>) -> Self {
        self.filter_version = Some(value);
        self
    }
    /// Maximum evaluations returned.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Opaque cursor returned in `meta.page.next_cursor` by the previous page. Invalid cursors return 400.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
}

/// ListDeploymentGateFeedbackOptionalParams is a struct for passing parameters to the method [`DeploymentGatesAPI::list_deployment_gate_feedback`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListDeploymentGateFeedbackOptionalParams {
    /// Maximum number of feedback records returned per page.
    pub page_size: Option<i64>,
    /// Opaque cursor returned in `meta.page.next_cursor` by the previous page. Invalid cursors return `400 Bad Request`.
    pub page_cursor: Option<String>,
}

impl ListDeploymentGateFeedbackOptionalParams {
    /// Maximum number of feedback records returned per page.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Opaque cursor returned in `meta.page.next_cursor` by the previous page. Invalid cursors return `400 Bad Request`.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
}

/// ListDeploymentGatesOptionalParams is a struct for passing parameters to the method [`DeploymentGatesAPI::list_deployment_gates`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListDeploymentGatesOptionalParams {
    /// Service name.
    pub filter_service: Option<String>,
    /// Environment name.
    pub filter_env: Option<String>,
    /// Gate identifier.
    pub filter_identifier: Option<String>,
    /// Dry-run state.
    pub filter_dry_run: Option<bool>,
    /// Cursor for pagination. Use the `meta.page.next_cursor` value from the previous response. Invalid cursors return 400.
    pub page_cursor: Option<String>,
    /// Number of results per page. Defaults to 50. Must be between 1 and 1000.
    pub page_size: Option<i64>,
}

impl ListDeploymentGatesOptionalParams {
    /// Service name.
    pub fn filter_service(mut self, value: String) -> Self {
        self.filter_service = Some(value);
        self
    }
    /// Environment name.
    pub fn filter_env(mut self, value: String) -> Self {
        self.filter_env = Some(value);
        self
    }
    /// Gate identifier.
    pub fn filter_identifier(mut self, value: String) -> Self {
        self.filter_identifier = Some(value);
        self
    }
    /// Dry-run state.
    pub fn filter_dry_run(mut self, value: bool) -> Self {
        self.filter_dry_run = Some(value);
        self
    }
    /// Cursor for pagination. Use the `meta.page.next_cursor` value from the previous response. Invalid cursors return 400.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Number of results per page. Defaults to 50. Must be between 1 and 1000.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// ListDeploymentRuleEvaluationsOptionalParams is a struct for passing parameters to the method [`DeploymentGatesAPI::list_deployment_rule_evaluations`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListDeploymentRuleEvaluationsOptionalParams {
    /// Inclusive gate evaluation start time. Defaults to 24 hours before the request. Together with `filter[to]`, the window may span no more than 30 days.
    pub filter_from: Option<chrono::DateTime<chrono::Utc>>,
    /// Exclusive gate evaluation start time. Defaults to the request time. Must be after `filter[from]`; the window may span no more than 30 days.
    pub filter_to: Option<chrono::DateTime<chrono::Utc>>,
    /// Gate evaluation UUID. No match returns an empty list.
    pub filter_gate_evaluation_id: Option<uuid::Uuid>,
    /// Rule evaluation UUID. No match returns an empty list.
    pub filter_evaluation_id: Option<uuid::Uuid>,
    /// Configured gate UUID. Just-in-time evaluations have no gate ID.
    pub filter_gate_id: Option<uuid::Uuid>,
    /// Configured rule UUID. Just-in-time rules have no rule ID.
    pub filter_rule_id: Option<uuid::Uuid>,
    /// Evaluated service values. Repeated or comma-separated values are combined with OR.
    pub filter_service: Option<Vec<String>>,
    /// Evaluated environment values. Repeated or comma-separated values are combined with OR.
    pub filter_env: Option<Vec<String>>,
    /// Gate identifier values. Repeated or comma-separated values are combined with OR.
    pub filter_identifier: Option<Vec<String>>,
    /// Evaluated deployment version values. Repeated or comma-separated values are combined with OR.
    pub filter_version: Option<Vec<String>>,
    /// Rule statuses. Repeated or comma-separated values are combined with OR.
    pub filter_status: Option<
        Vec<crate::datadogV2::model::DeploymentGatesEvaluationResultResponseAttributesGateStatus>,
    >,
    /// Rule types. Repeated or comma-separated values are combined with OR.
    /// Defaults to all rule types.
    pub filter_type: Option<Vec<crate::datadogV2::model::DeploymentGateRuleEvaluationType>>,
    /// Rule-level dry-run state. A failed dry-run rule is ignored when computing the gate outcome.
    pub filter_dry_run: Option<bool>,
    /// Gate-level dry-run state. A failed dry-run gate blocks but does not stop deployment.
    pub filter_gate_dry_run: Option<bool>,
    /// Rule names. Repeated or comma-separated values are combined with OR.
    pub filter_name: Option<Vec<String>>,
    /// Maximum rule evaluations returned.
    pub page_size: Option<i64>,
    /// Opaque cursor returned in `meta.page.next_cursor` by the previous page. Invalid cursors return 400.
    pub page_cursor: Option<String>,
}

impl ListDeploymentRuleEvaluationsOptionalParams {
    /// Inclusive gate evaluation start time. Defaults to 24 hours before the request. Together with `filter[to]`, the window may span no more than 30 days.
    pub fn filter_from(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.filter_from = Some(value);
        self
    }
    /// Exclusive gate evaluation start time. Defaults to the request time. Must be after `filter[from]`; the window may span no more than 30 days.
    pub fn filter_to(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.filter_to = Some(value);
        self
    }
    /// Gate evaluation UUID. No match returns an empty list.
    pub fn filter_gate_evaluation_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_gate_evaluation_id = Some(value);
        self
    }
    /// Rule evaluation UUID. No match returns an empty list.
    pub fn filter_evaluation_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_evaluation_id = Some(value);
        self
    }
    /// Configured gate UUID. Just-in-time evaluations have no gate ID.
    pub fn filter_gate_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_gate_id = Some(value);
        self
    }
    /// Configured rule UUID. Just-in-time rules have no rule ID.
    pub fn filter_rule_id(mut self, value: uuid::Uuid) -> Self {
        self.filter_rule_id = Some(value);
        self
    }
    /// Evaluated service values. Repeated or comma-separated values are combined with OR.
    pub fn filter_service(mut self, value: Vec<String>) -> Self {
        self.filter_service = Some(value);
        self
    }
    /// Evaluated environment values. Repeated or comma-separated values are combined with OR.
    pub fn filter_env(mut self, value: Vec<String>) -> Self {
        self.filter_env = Some(value);
        self
    }
    /// Gate identifier values. Repeated or comma-separated values are combined with OR.
    pub fn filter_identifier(mut self, value: Vec<String>) -> Self {
        self.filter_identifier = Some(value);
        self
    }
    /// Evaluated deployment version values. Repeated or comma-separated values are combined with OR.
    pub fn filter_version(mut self, value: Vec<String>) -> Self {
        self.filter_version = Some(value);
        self
    }
    /// Rule statuses. Repeated or comma-separated values are combined with OR.
    pub fn filter_status(
        mut self,
        value: Vec<
            crate::datadogV2::model::DeploymentGatesEvaluationResultResponseAttributesGateStatus,
        >,
    ) -> Self {
        self.filter_status = Some(value);
        self
    }
    /// Rule types. Repeated or comma-separated values are combined with OR.
    /// Defaults to all rule types.
    pub fn filter_type(
        mut self,
        value: Vec<crate::datadogV2::model::DeploymentGateRuleEvaluationType>,
    ) -> Self {
        self.filter_type = Some(value);
        self
    }
    /// Rule-level dry-run state. A failed dry-run rule is ignored when computing the gate outcome.
    pub fn filter_dry_run(mut self, value: bool) -> Self {
        self.filter_dry_run = Some(value);
        self
    }
    /// Gate-level dry-run state. A failed dry-run gate blocks but does not stop deployment.
    pub fn filter_gate_dry_run(mut self, value: bool) -> Self {
        self.filter_gate_dry_run = Some(value);
        self
    }
    /// Rule names. Repeated or comma-separated values are combined with OR.
    pub fn filter_name(mut self, value: Vec<String>) -> Self {
        self.filter_name = Some(value);
        self
    }
    /// Maximum rule evaluations returned.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Opaque cursor returned in `meta.page.next_cursor` by the previous page. Invalid cursors return 400.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
}

/// CreateDeploymentGateError is a struct for typed errors of method [`DeploymentGatesAPI::create_deployment_gate`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateDeploymentGateError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// CreateDeploymentGateEvaluationFeedbackError is a struct for typed errors of method [`DeploymentGatesAPI::create_deployment_gate_evaluation_feedback`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateDeploymentGateEvaluationFeedbackError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateDeploymentRuleError is a struct for typed errors of method [`DeploymentGatesAPI::create_deployment_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateDeploymentRuleError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// DeleteDeploymentGateError is a struct for typed errors of method [`DeploymentGatesAPI::delete_deployment_gate`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteDeploymentGateError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDGatesNotFoundResponse(crate::datadogV2::model::HTTPCDGatesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// DeleteDeploymentRuleError is a struct for typed errors of method [`DeploymentGatesAPI::delete_deployment_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteDeploymentRuleError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDGatesNotFoundResponse(crate::datadogV2::model::HTTPCDGatesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// GetDeploymentGateError is a struct for typed errors of method [`DeploymentGatesAPI::get_deployment_gate`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetDeploymentGateError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDGatesNotFoundResponse(crate::datadogV2::model::HTTPCDGatesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// GetDeploymentGateRulesError is a struct for typed errors of method [`DeploymentGatesAPI::get_deployment_gate_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetDeploymentGateRulesError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// GetDeploymentGatesEvaluationResultError is a struct for typed errors of method [`DeploymentGatesAPI::get_deployment_gates_evaluation_result`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetDeploymentGatesEvaluationResultError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDGatesNotFoundResponse(crate::datadogV2::model::HTTPCDGatesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// GetDeploymentRuleError is a struct for typed errors of method [`DeploymentGatesAPI::get_deployment_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetDeploymentRuleError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDRulesNotFoundResponse(crate::datadogV2::model::HTTPCDRulesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// ListDeploymentGateEvaluationFeedbackError is a struct for typed errors of method [`DeploymentGatesAPI::list_deployment_gate_evaluation_feedback`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListDeploymentGateEvaluationFeedbackError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListDeploymentGateEvaluationsError is a struct for typed errors of method [`DeploymentGatesAPI::list_deployment_gate_evaluations`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListDeploymentGateEvaluationsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListDeploymentGateFeedbackError is a struct for typed errors of method [`DeploymentGatesAPI::list_deployment_gate_feedback`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListDeploymentGateFeedbackError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListDeploymentGatesError is a struct for typed errors of method [`DeploymentGatesAPI::list_deployment_gates`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListDeploymentGatesError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// ListDeploymentRuleEvaluationsError is a struct for typed errors of method [`DeploymentGatesAPI::list_deployment_rule_evaluations`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListDeploymentRuleEvaluationsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// TriggerDeploymentGatesEvaluationError is a struct for typed errors of method [`DeploymentGatesAPI::trigger_deployment_gates_evaluation`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TriggerDeploymentGatesEvaluationError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDGatesNotFoundResponse(crate::datadogV2::model::HTTPCDGatesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// UpdateDeploymentGateError is a struct for typed errors of method [`DeploymentGatesAPI::update_deployment_gate`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateDeploymentGateError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDGatesNotFoundResponse(crate::datadogV2::model::HTTPCDGatesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// UpdateDeploymentGateEvaluationFeedbackError is a struct for typed errors of method [`DeploymentGatesAPI::update_deployment_gate_evaluation_feedback`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateDeploymentGateEvaluationFeedbackError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateDeploymentRuleError is a struct for typed errors of method [`DeploymentGatesAPI::update_deployment_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateDeploymentRuleError {
    HTTPCDGatesBadRequestResponse(crate::datadogV2::model::HTTPCDGatesBadRequestResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    HTTPCDRulesNotFoundResponse(crate::datadogV2::model::HTTPCDRulesNotFoundResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    HTTPCIAppErrors(crate::datadogV2::model::HTTPCIAppErrors),
    UnknownValue(serde_json::Value),
}

/// Manage Deployment Gates using this API to reduce the likelihood and impact of incidents caused by deployments. See the [Deployment Gates documentation](<https://docs.datadoghq.com/deployment_gates/>) for more information.
#[derive(Debug, Clone)]
pub struct DeploymentGatesAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for DeploymentGatesAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl DeploymentGatesAPI {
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

    /// Create a deployment gate for a specific environment or for all environments using `*`.
    /// A gate for all environments and a gate for a specific environment cannot coexist for the
    /// same organization, service, and identifier. A conflicting creation returns 400 Bad Request.
    pub async fn create_deployment_gate(
        &self,
        body: crate::datadogV2::model::CreateDeploymentGateParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateResponse,
        datadog::Error<CreateDeploymentGateError>,
    > {
        match self.create_deployment_gate_with_http_info(body).await {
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

    /// Create a deployment gate for a specific environment or for all environments using `*`.
    /// A gate for all environments and a gate for a specific environment cannot coexist for the
    /// same organization, service, and identifier. A conflicting creation returns 400 Bad Request.
    pub async fn create_deployment_gate_with_http_info(
        &self,
        body: crate::datadogV2::model::CreateDeploymentGateParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateResponse>,
        datadog::Error<CreateDeploymentGateError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_deployment_gate";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates",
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateResponse>(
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
            let local_entity: Option<CreateDeploymentGateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Submit feedback (a verdict and an optional comment) on a finished deployment gate evaluation or one of its rule evaluations.
    /// Omit `rule_evaluation_id` for gate-level feedback. For per-rule feedback, provide the UUID of a rule evaluation that belongs to `{id}`.
    ///
    /// Feedback can be submitted only on passed or failed evaluations that are still within retention. Expired or missing evaluations return `404 Not Found`.
    ///
    /// Each user may submit at most one feedback record per target (gate evaluation or rule evaluation). If feedback already exists for that target, the endpoint returns `409 Conflict`. Use the feedback UUID in `errors[0].meta.existing_id` to update the existing record instead.
    pub async fn create_deployment_gate_evaluation_feedback(
        &self,
        id: uuid::Uuid,
        body: crate::datadogV2::model::CreateDeploymentGateEvaluationFeedbackRequest,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateFeedbackResponse,
        datadog::Error<CreateDeploymentGateEvaluationFeedbackError>,
    > {
        match self
            .create_deployment_gate_evaluation_feedback_with_http_info(id, body)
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

    /// Submit feedback (a verdict and an optional comment) on a finished deployment gate evaluation or one of its rule evaluations.
    /// Omit `rule_evaluation_id` for gate-level feedback. For per-rule feedback, provide the UUID of a rule evaluation that belongs to `{id}`.
    ///
    /// Feedback can be submitted only on passed or failed evaluations that are still within retention. Expired or missing evaluations return `404 Not Found`.
    ///
    /// Each user may submit at most one feedback record per target (gate evaluation or rule evaluation). If feedback already exists for that target, the endpoint returns `409 Conflict`. Use the feedback UUID in `errors[0].meta.existing_id` to update the existing record instead.
    pub async fn create_deployment_gate_evaluation_feedback_with_http_info(
        &self,
        id: uuid::Uuid,
        body: crate::datadogV2::model::CreateDeploymentGateEvaluationFeedbackRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateFeedbackResponse>,
        datadog::Error<CreateDeploymentGateEvaluationFeedbackError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_deployment_gate_evaluation_feedback";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_deployment_gate_evaluation_feedback' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/evaluations/{id}/feedback",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string())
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateFeedbackResponse>(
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
            let local_entity: Option<CreateDeploymentGateEvaluationFeedbackError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to create a deployment rule. A gate for the rule must already exist.
    pub async fn create_deployment_rule(
        &self,
        gate_id: String,
        body: crate::datadogV2::model::CreateDeploymentRuleParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentRuleResponse,
        datadog::Error<CreateDeploymentRuleError>,
    > {
        match self
            .create_deployment_rule_with_http_info(gate_id, body)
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

    /// Endpoint to create a deployment rule. A gate for the rule must already exist.
    pub async fn create_deployment_rule_with_http_info(
        &self,
        gate_id: String,
        body: crate::datadogV2::model::CreateDeploymentRuleParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentRuleResponse>,
        datadog::Error<CreateDeploymentRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_deployment_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{gate_id}/rules",
            local_configuration.get_operation_host(local_operation_id),
            gate_id = datadog::urlencode(gate_id)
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentRuleResponse>(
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
            let local_entity: Option<CreateDeploymentRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to delete a deployment gate. Rules associated with the gate are also deleted.
    pub async fn delete_deployment_gate(
        &self,
        id: String,
    ) -> Result<(), datadog::Error<DeleteDeploymentGateError>> {
        match self.delete_deployment_gate_with_http_info(id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Endpoint to delete a deployment gate. Rules associated with the gate are also deleted.
    pub async fn delete_deployment_gate_with_http_info(
        &self,
        id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteDeploymentGateError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_deployment_gate";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{id}",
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
            let local_entity: Option<DeleteDeploymentGateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to delete a deployment rule.
    pub async fn delete_deployment_rule(
        &self,
        gate_id: String,
        id: String,
    ) -> Result<(), datadog::Error<DeleteDeploymentRuleError>> {
        match self
            .delete_deployment_rule_with_http_info(gate_id, id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Endpoint to delete a deployment rule.
    pub async fn delete_deployment_rule_with_http_info(
        &self,
        gate_id: String,
        id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteDeploymentRuleError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_deployment_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{gate_id}/rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            gate_id = datadog::urlencode(gate_id),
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
            let local_entity: Option<DeleteDeploymentRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to get a deployment gate.
    pub async fn get_deployment_gate(
        &self,
        id: String,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateResponse,
        datadog::Error<GetDeploymentGateError>,
    > {
        match self.get_deployment_gate_with_http_info(id).await {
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

    /// Endpoint to get a deployment gate.
    pub async fn get_deployment_gate_with_http_info(
        &self,
        id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateResponse>,
        datadog::Error<GetDeploymentGateError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_deployment_gate";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id)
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateResponse>(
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
            let local_entity: Option<GetDeploymentGateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to get rules for a deployment gate.
    pub async fn get_deployment_gate_rules(
        &self,
        gate_id: String,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateRulesResponse,
        datadog::Error<GetDeploymentGateRulesError>,
    > {
        match self.get_deployment_gate_rules_with_http_info(gate_id).await {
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

    /// Endpoint to get rules for a deployment gate.
    pub async fn get_deployment_gate_rules_with_http_info(
        &self,
        gate_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateRulesResponse>,
        datadog::Error<GetDeploymentGateRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_deployment_gate_rules";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{gate_id}/rules",
            local_configuration.get_operation_host(local_operation_id),
            gate_id = datadog::urlencode(gate_id)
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateRulesResponse>(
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
            let local_entity: Option<GetDeploymentGateRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Retrieves the result of a deployment gate evaluation by its evaluation ID.
    /// If the evaluation is still in progress, `data.attributes.gate_status` will be `in_progress`;
    /// continue polling until it returns `pass` or `fail`.
    /// Polling every 10-20 seconds is recommended.
    /// The endpoint may return a 404 if called too soon after triggering; retry after a few seconds.
    pub async fn get_deployment_gates_evaluation_result(
        &self,
        id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::DeploymentGatesEvaluationResultResponse,
        datadog::Error<GetDeploymentGatesEvaluationResultError>,
    > {
        match self
            .get_deployment_gates_evaluation_result_with_http_info(id)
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

    /// Retrieves the result of a deployment gate evaluation by its evaluation ID.
    /// If the evaluation is still in progress, `data.attributes.gate_status` will be `in_progress`;
    /// continue polling until it returns `pass` or `fail`.
    /// Polling every 10-20 seconds is recommended.
    /// The endpoint may return a 404 if called too soon after triggering; retry after a few seconds.
    pub async fn get_deployment_gates_evaluation_result_with_http_info(
        &self,
        id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGatesEvaluationResultResponse>,
        datadog::Error<GetDeploymentGatesEvaluationResultError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_deployment_gates_evaluation_result";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployments/gates/evaluation/{id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string())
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
                crate::datadogV2::model::DeploymentGatesEvaluationResultResponse,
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
            let local_entity: Option<GetDeploymentGatesEvaluationResultError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to get a deployment rule.
    pub async fn get_deployment_rule(
        &self,
        gate_id: String,
        id: String,
    ) -> Result<
        crate::datadogV2::model::DeploymentRuleResponse,
        datadog::Error<GetDeploymentRuleError>,
    > {
        match self.get_deployment_rule_with_http_info(gate_id, id).await {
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

    /// Endpoint to get a deployment rule.
    pub async fn get_deployment_rule_with_http_info(
        &self,
        gate_id: String,
        id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentRuleResponse>,
        datadog::Error<GetDeploymentRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_deployment_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{gate_id}/rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            gate_id = datadog::urlencode(gate_id),
            id = datadog::urlencode(id)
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentRuleResponse>(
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
            let local_entity: Option<GetDeploymentRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns all feedback records (both gate-level and per-rule) submitted for a specific deployment gate evaluation.
    /// Each record includes `is_own`, which indicates whether the authenticated user authored that feedback.
    pub async fn list_deployment_gate_evaluation_feedback(
        &self,
        id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateEvaluationFeedbackListResponse,
        datadog::Error<ListDeploymentGateEvaluationFeedbackError>,
    > {
        match self
            .list_deployment_gate_evaluation_feedback_with_http_info(id)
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

    /// Returns all feedback records (both gate-level and per-rule) submitted for a specific deployment gate evaluation.
    /// Each record includes `is_own`, which indicates whether the authenticated user authored that feedback.
    pub async fn list_deployment_gate_evaluation_feedback_with_http_info(
        &self,
        id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV2::model::DeploymentGateEvaluationFeedbackListResponse,
        >,
        datadog::Error<ListDeploymentGateEvaluationFeedbackError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_deployment_gate_evaluation_feedback";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_deployment_gate_evaluation_feedback' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/evaluations/{id}/feedback",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string())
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
                crate::datadogV2::model::DeploymentGateEvaluationFeedbackListResponse,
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
            let local_entity: Option<ListDeploymentGateEvaluationFeedbackError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns deployment gate evaluations started in a maximum 30-day window (the default is the previous 24 hours).
    /// Results are ordered by start time, newest first.
    /// In-progress state is near-real-time and mutable. Finished state is eventually consistent.
    pub async fn list_deployment_gate_evaluations(
        &self,
        params: ListDeploymentGateEvaluationsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateEvaluationsResponse,
        datadog::Error<ListDeploymentGateEvaluationsError>,
    > {
        match self
            .list_deployment_gate_evaluations_with_http_info(params)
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

    pub fn list_deployment_gate_evaluations_with_pagination(
        &self,
        mut params: ListDeploymentGateEvaluationsOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::DeploymentGateEvaluationData,
            datadog::Error<ListDeploymentGateEvaluationsError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i64 = 20;
            if params.page_size.is_none() {
                params.page_size = Some(page_size);
            } else {
                page_size = params.page_size.unwrap().clone();
            }
            loop {
                let resp = self.list_deployment_gate_evaluations(params.clone()).await?;

                let r = resp.data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(next_cursor) = resp.meta.page.next_cursor else { break };

                params.page_cursor = Some(next_cursor);
            }
        }
    }

    /// Returns deployment gate evaluations started in a maximum 30-day window (the default is the previous 24 hours).
    /// Results are ordered by start time, newest first.
    /// In-progress state is near-real-time and mutable. Finished state is eventually consistent.
    pub async fn list_deployment_gate_evaluations_with_http_info(
        &self,
        params: ListDeploymentGateEvaluationsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateEvaluationsResponse>,
        datadog::Error<ListDeploymentGateEvaluationsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_deployment_gate_evaluations";

        // unbox and build optional parameters
        let filter_from = params.filter_from;
        let filter_to = params.filter_to;
        let filter_service = params.filter_service;
        let filter_env = params.filter_env;
        let filter_identifier = params.filter_identifier;
        let filter_status = params.filter_status;
        let filter_dry_run = params.filter_dry_run;
        let filter_evaluation_id = params.filter_evaluation_id;
        let filter_gate_id = params.filter_gate_id;
        let filter_version = params.filter_version;
        let page_size = params.page_size;
        let page_cursor = params.page_cursor;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/evaluations",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_from {
            local_req_builder = local_req_builder.query(&[(
                "filter[from]",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local_query_param) = filter_to {
            local_req_builder = local_req_builder.query(&[(
                "filter[to]",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local) = filter_service {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[service]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_env {
            for param in local {
                local_req_builder = local_req_builder.query(&[("filter[env]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_identifier {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[identifier]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_status {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[status]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_dry_run {
            local_req_builder =
                local_req_builder.query(&[("filter[dry_run]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_evaluation_id {
            local_req_builder = local_req_builder
                .query(&[("filter[evaluation_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_gate_id {
            local_req_builder =
                local_req_builder.query(&[("filter[gate_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[version]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateEvaluationsResponse>(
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
            let local_entity: Option<ListDeploymentGateEvaluationsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a cursor-paginated list of feedback records across evaluations for a configured deployment gate.
    /// Use `page[cursor]` and `page[size]` query parameters to paginate through results.
    pub async fn list_deployment_gate_feedback(
        &self,
        id: uuid::Uuid,
        params: ListDeploymentGateFeedbackOptionalParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateFeedbackListResponse,
        datadog::Error<ListDeploymentGateFeedbackError>,
    > {
        match self
            .list_deployment_gate_feedback_with_http_info(id, params)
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

    pub fn list_deployment_gate_feedback_with_pagination(
        &self,
        id: uuid::Uuid,
        mut params: ListDeploymentGateFeedbackOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::DeploymentGateFeedbackData,
            datadog::Error<ListDeploymentGateFeedbackError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i64 = 50;
            if params.page_size.is_none() {
                params.page_size = Some(page_size);
            } else {
                page_size = params.page_size.unwrap().clone();
            }
            loop {
                let resp = self.list_deployment_gate_feedback( id.clone(),params.clone()).await?;

                let r = resp.data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(next_cursor) = resp.meta.page.next_cursor else { break };

                params.page_cursor = Some(next_cursor);
            }
        }
    }

    /// Returns a cursor-paginated list of feedback records across evaluations for a configured deployment gate.
    /// Use `page[cursor]` and `page[size]` query parameters to paginate through results.
    pub async fn list_deployment_gate_feedback_with_http_info(
        &self,
        id: uuid::Uuid,
        params: ListDeploymentGateFeedbackOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateFeedbackListResponse>,
        datadog::Error<ListDeploymentGateFeedbackError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_deployment_gate_feedback";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_deployment_gate_feedback' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_cursor = params.page_cursor;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{id}/feedback",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateFeedbackListResponse>(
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
            let local_entity: Option<ListDeploymentGateFeedbackError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns a paginated list of all deployment gates for the organization.
    /// Use `page[cursor]` and `page[size]` query parameters to paginate through results.
    pub async fn list_deployment_gates(
        &self,
        params: ListDeploymentGatesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentGatesListResponse,
        datadog::Error<ListDeploymentGatesError>,
    > {
        match self.list_deployment_gates_with_http_info(params).await {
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

    /// Returns a paginated list of all deployment gates for the organization.
    /// Use `page[cursor]` and `page[size]` query parameters to paginate through results.
    pub async fn list_deployment_gates_with_http_info(
        &self,
        params: ListDeploymentGatesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGatesListResponse>,
        datadog::Error<ListDeploymentGatesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_deployment_gates";

        // unbox and build optional parameters
        let filter_service = params.filter_service;
        let filter_env = params.filter_env;
        let filter_identifier = params.filter_identifier;
        let filter_dry_run = params.filter_dry_run;
        let page_cursor = params.page_cursor;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_service {
            local_req_builder =
                local_req_builder.query(&[("filter[service]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_env {
            local_req_builder =
                local_req_builder.query(&[("filter[env]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_identifier {
            local_req_builder =
                local_req_builder.query(&[("filter[identifier]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_dry_run {
            local_req_builder =
                local_req_builder.query(&[("filter[dry_run]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGatesListResponse>(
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
            let local_entity: Option<ListDeploymentGatesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Returns rule evaluations whose gate evaluation started in a maximum 30-day window (the default is the previous 24 hours).
    /// Filter by gate, rule, gate evaluation, or rule evaluation ID; omit IDs for cross-evaluation searches.
    /// Results are ordered by start time, newest first.
    /// In-progress state is near-real-time and mutable. Finished state is eventually consistent.
    /// Gate-level and rule-level dry-run states are independent.
    /// Pagination is deterministic but not snapshot isolated; clients should deduplicate by rule evaluation ID.
    pub async fn list_deployment_rule_evaluations(
        &self,
        params: ListDeploymentRuleEvaluationsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateRuleEvaluationsResponse,
        datadog::Error<ListDeploymentRuleEvaluationsError>,
    > {
        match self
            .list_deployment_rule_evaluations_with_http_info(params)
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

    pub fn list_deployment_rule_evaluations_with_pagination(
        &self,
        mut params: ListDeploymentRuleEvaluationsOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::DeploymentGateRuleEvaluationData,
            datadog::Error<ListDeploymentRuleEvaluationsError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i64 = 50;
            if params.page_size.is_none() {
                params.page_size = Some(page_size);
            } else {
                page_size = params.page_size.unwrap().clone();
            }
            loop {
                let resp = self.list_deployment_rule_evaluations(params.clone()).await?;

                let r = resp.data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(next_cursor) = resp.meta.page.next_cursor else { break };

                params.page_cursor = Some(next_cursor);
            }
        }
    }

    /// Returns rule evaluations whose gate evaluation started in a maximum 30-day window (the default is the previous 24 hours).
    /// Filter by gate, rule, gate evaluation, or rule evaluation ID; omit IDs for cross-evaluation searches.
    /// Results are ordered by start time, newest first.
    /// In-progress state is near-real-time and mutable. Finished state is eventually consistent.
    /// Gate-level and rule-level dry-run states are independent.
    /// Pagination is deterministic but not snapshot isolated; clients should deduplicate by rule evaluation ID.
    pub async fn list_deployment_rule_evaluations_with_http_info(
        &self,
        params: ListDeploymentRuleEvaluationsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateRuleEvaluationsResponse>,
        datadog::Error<ListDeploymentRuleEvaluationsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_deployment_rule_evaluations";

        // unbox and build optional parameters
        let filter_from = params.filter_from;
        let filter_to = params.filter_to;
        let filter_gate_evaluation_id = params.filter_gate_evaluation_id;
        let filter_evaluation_id = params.filter_evaluation_id;
        let filter_gate_id = params.filter_gate_id;
        let filter_rule_id = params.filter_rule_id;
        let filter_service = params.filter_service;
        let filter_env = params.filter_env;
        let filter_identifier = params.filter_identifier;
        let filter_version = params.filter_version;
        let filter_status = params.filter_status;
        let filter_type = params.filter_type;
        let filter_dry_run = params.filter_dry_run;
        let filter_gate_dry_run = params.filter_gate_dry_run;
        let filter_name = params.filter_name;
        let page_size = params.page_size;
        let page_cursor = params.page_cursor;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/evaluations/rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_from {
            local_req_builder = local_req_builder.query(&[(
                "filter[from]",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local_query_param) = filter_to {
            local_req_builder = local_req_builder.query(&[(
                "filter[to]",
                &local_query_param.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            )]);
        };
        if let Some(ref local_query_param) = filter_gate_evaluation_id {
            local_req_builder = local_req_builder
                .query(&[("filter[gate_evaluation_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_evaluation_id {
            local_req_builder = local_req_builder
                .query(&[("filter[evaluation_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_gate_id {
            local_req_builder =
                local_req_builder.query(&[("filter[gate_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_rule_id {
            local_req_builder =
                local_req_builder.query(&[("filter[rule_id]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_service {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[service]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_env {
            for param in local {
                local_req_builder = local_req_builder.query(&[("filter[env]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_identifier {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[identifier]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_version {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[version]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_status {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[status]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_type {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[type]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_dry_run {
            local_req_builder =
                local_req_builder.query(&[("filter[dry_run]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_gate_dry_run {
            local_req_builder = local_req_builder
                .query(&[("filter[gate_dry_run]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_name {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[name]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::DeploymentGateRuleEvaluationsResponse,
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
            let local_entity: Option<ListDeploymentRuleEvaluationsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Triggers an asynchronous deployment gate evaluation for the given service and environment.
    /// Returns an evaluation ID that can be used to poll for the result via the
    /// `GET /api/v2/deployments/gates/evaluation/{id}` endpoint.
    ///
    /// When the `configuration` attribute is provided, rules are evaluated inline from that configuration
    /// and no pre-configured gate is required. When `configuration` is omitted, rules are resolved from the
    /// gate pre-configured for the given service and environment through the Datadog UI, API, or Terraform.
    pub async fn trigger_deployment_gates_evaluation(
        &self,
        body: crate::datadogV2::model::DeploymentGatesEvaluationRequest,
    ) -> Result<
        crate::datadogV2::model::DeploymentGatesEvaluationResponse,
        datadog::Error<TriggerDeploymentGatesEvaluationError>,
    > {
        match self
            .trigger_deployment_gates_evaluation_with_http_info(body)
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

    /// Triggers an asynchronous deployment gate evaluation for the given service and environment.
    /// Returns an evaluation ID that can be used to poll for the result via the
    /// `GET /api/v2/deployments/gates/evaluation/{id}` endpoint.
    ///
    /// When the `configuration` attribute is provided, rules are evaluated inline from that configuration
    /// and no pre-configured gate is required. When `configuration` is omitted, rules are resolved from the
    /// gate pre-configured for the given service and environment through the Datadog UI, API, or Terraform.
    pub async fn trigger_deployment_gates_evaluation_with_http_info(
        &self,
        body: crate::datadogV2::model::DeploymentGatesEvaluationRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGatesEvaluationResponse>,
        datadog::Error<TriggerDeploymentGatesEvaluationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.trigger_deployment_gates_evaluation";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployments/gates/evaluation",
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGatesEvaluationResponse>(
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
            let local_entity: Option<TriggerDeploymentGatesEvaluationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to update a deployment gate.
    pub async fn update_deployment_gate(
        &self,
        id: String,
        body: crate::datadogV2::model::UpdateDeploymentGateParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateResponse,
        datadog::Error<UpdateDeploymentGateError>,
    > {
        match self.update_deployment_gate_with_http_info(id, body).await {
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

    /// Endpoint to update a deployment gate.
    pub async fn update_deployment_gate_with_http_info(
        &self,
        id: String,
        body: crate::datadogV2::model::UpdateDeploymentGateParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateResponse>,
        datadog::Error<UpdateDeploymentGateError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_deployment_gate";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{id}",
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateResponse>(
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
            let local_entity: Option<UpdateDeploymentGateError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update an existing deployment gate evaluation feedback record authored by the authenticated user.
    /// Provide at least one of `verdict` (or legacy `feedback`) or `comment`.
    /// Omitting `comment` (or passing `null`) preserves the existing comment; passing an empty string clears it.
    /// Returns `403 Forbidden` if the feedback was authored by a different user.
    pub async fn update_deployment_gate_evaluation_feedback(
        &self,
        id: uuid::Uuid,
        feedback_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateDeploymentGateEvaluationFeedbackRequest,
    ) -> Result<
        crate::datadogV2::model::DeploymentGateFeedbackResponse,
        datadog::Error<UpdateDeploymentGateEvaluationFeedbackError>,
    > {
        match self
            .update_deployment_gate_evaluation_feedback_with_http_info(id, feedback_id, body)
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

    /// Update an existing deployment gate evaluation feedback record authored by the authenticated user.
    /// Provide at least one of `verdict` (or legacy `feedback`) or `comment`.
    /// Omitting `comment` (or passing `null`) preserves the existing comment; passing an empty string clears it.
    /// Returns `403 Forbidden` if the feedback was authored by a different user.
    pub async fn update_deployment_gate_evaluation_feedback_with_http_info(
        &self,
        id: uuid::Uuid,
        feedback_id: uuid::Uuid,
        body: crate::datadogV2::model::UpdateDeploymentGateEvaluationFeedbackRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentGateFeedbackResponse>,
        datadog::Error<UpdateDeploymentGateEvaluationFeedbackError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_deployment_gate_evaluation_feedback";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_deployment_gate_evaluation_feedback' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/evaluations/{id}/feedback/{feedback_id}",
            local_configuration.get_operation_host(local_operation_id),
            id = datadog::urlencode(id.to_string()),
            feedback_id = datadog::urlencode(feedback_id.to_string())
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentGateFeedbackResponse>(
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
            let local_entity: Option<UpdateDeploymentGateEvaluationFeedbackError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Endpoint to update a deployment rule.
    pub async fn update_deployment_rule(
        &self,
        gate_id: String,
        id: String,
        body: crate::datadogV2::model::UpdateDeploymentRuleParams,
    ) -> Result<
        crate::datadogV2::model::DeploymentRuleResponse,
        datadog::Error<UpdateDeploymentRuleError>,
    > {
        match self
            .update_deployment_rule_with_http_info(gate_id, id, body)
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

    /// Endpoint to update a deployment rule.
    pub async fn update_deployment_rule_with_http_info(
        &self,
        gate_id: String,
        id: String,
        body: crate::datadogV2::model::UpdateDeploymentRuleParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::DeploymentRuleResponse>,
        datadog::Error<UpdateDeploymentRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_deployment_rule";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/deployment_gates/{gate_id}/rules/{id}",
            local_configuration.get_operation_host(local_operation_id),
            gate_id = datadog::urlencode(gate_id),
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
            match serde_json::from_str::<crate::datadogV2::model::DeploymentRuleResponse>(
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
            let local_entity: Option<UpdateDeploymentRuleError> =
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
