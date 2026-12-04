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

/// ListSecurityIaCCustomRuleRevisionsOptionalParams is a struct for passing parameters to the method [`CodeSecurityAPI::list_security_ia_c_custom_rule_revisions`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityIaCCustomRuleRevisionsOptionalParams {
    /// The number of revisions per page, between 1 and 100.
    pub page_size: Option<i64>,
    /// The page to return, starting at `0`.
    pub page_number: Option<i64>,
}

impl ListSecurityIaCCustomRuleRevisionsOptionalParams {
    /// The number of revisions per page, between 1 and 100.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// The page to return, starting at `0`.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
}

/// ListSecurityIaCCustomRulesOptionalParams is a struct for passing parameters to the method [`CodeSecurityAPI::list_security_ia_c_custom_rules`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSecurityIaCCustomRulesOptionalParams {
    /// The number of rules per page, between 1 and 1000.
    pub page_size: Option<i64>,
    /// The page to return, starting at `0`.
    pub page_number: Option<i64>,
    /// Return only the rules of this platform.
    pub filter_platform: Option<crate::datadogV2::model::SecurityIaCCustomRulePlatform>,
    /// Return only the rules of this provider, for example `aws`. The match ignores case.
    pub filter_provider: Option<String>,
    /// Set to `true` to return only published rules, or `false` to return only drafts.
    pub filter_is_published: Option<bool>,
    /// Return only the rules whose ID, name, description, or provider contains this text.
    /// The match ignores case.
    pub filter_query: Option<String>,
}

impl ListSecurityIaCCustomRulesOptionalParams {
    /// The number of rules per page, between 1 and 1000.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// The page to return, starting at `0`.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Return only the rules of this platform.
    pub fn filter_platform(
        mut self,
        value: crate::datadogV2::model::SecurityIaCCustomRulePlatform,
    ) -> Self {
        self.filter_platform = Some(value);
        self
    }
    /// Return only the rules of this provider, for example `aws`. The match ignores case.
    pub fn filter_provider(mut self, value: String) -> Self {
        self.filter_provider = Some(value);
        self
    }
    /// Set to `true` to return only published rules, or `false` to return only drafts.
    pub fn filter_is_published(mut self, value: bool) -> Self {
        self.filter_is_published = Some(value);
        self
    }
    /// Return only the rules whose ID, name, description, or provider contains this text.
    /// The match ignores case.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
}

/// CreateSecurityIaCCustomRuleError is a struct for typed errors of method [`CodeSecurityAPI::create_security_ia_c_custom_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateSecurityIaCCustomRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteSecurityIaCCustomRuleError is a struct for typed errors of method [`CodeSecurityAPI::delete_security_ia_c_custom_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteSecurityIaCCustomRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetSecurityIaCCustomRuleError is a struct for typed errors of method [`CodeSecurityAPI::get_security_ia_c_custom_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetSecurityIaCCustomRuleError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityIaCCustomRuleRevisionsError is a struct for typed errors of method [`CodeSecurityAPI::list_security_ia_c_custom_rule_revisions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityIaCCustomRuleRevisionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSecurityIaCCustomRulesError is a struct for typed errors of method [`CodeSecurityAPI::list_security_ia_c_custom_rules`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSecurityIaCCustomRulesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// PublishSecurityIaCCustomRuleError is a struct for typed errors of method [`CodeSecurityAPI::publish_security_ia_c_custom_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PublishSecurityIaCCustomRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateSecurityIaCCustomRuleError is a struct for typed errors of method [`CodeSecurityAPI::update_security_ia_c_custom_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateSecurityIaCCustomRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ValidateSecurityIaCCustomRuleError is a struct for typed errors of method [`CodeSecurityAPI::validate_security_ia_c_custom_rule`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ValidateSecurityIaCCustomRuleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Manage the configuration of Code Security, such as custom IaC (Infrastructure as Code) rules written in Rego.
/// See [Code Security](<https://docs.datadoghq.com/security/code_security/>) for more information.
#[derive(Debug, Clone)]
pub struct CodeSecurityAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for CodeSecurityAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl CodeSecurityAPI {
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

    /// Create a custom IaC (Infrastructure as Code) rule written in Rego, and store its first revision.
    /// The rule is created as a draft, which scans skip.
    /// Publish it with `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}/publish`.
    /// A request that sets `is_published` returns `400`.
    /// Check the Rego with `POST /api/v2/security/code_security/iac_custom_rules/validate` before you create the rule.
    /// The request returns `409` when a rule with the same ID exists.
    pub async fn create_security_ia_c_custom_rule(
        &self,
        body: crate::datadogV2::model::SecurityIaCCustomRuleCreateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityIaCCustomRuleResponse,
        datadog::Error<CreateSecurityIaCCustomRuleError>,
    > {
        match self
            .create_security_ia_c_custom_rule_with_http_info(body)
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

    /// Create a custom IaC (Infrastructure as Code) rule written in Rego, and store its first revision.
    /// The rule is created as a draft, which scans skip.
    /// Publish it with `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}/publish`.
    /// A request that sets `is_published` returns `400`.
    /// Check the Rego with `POST /api/v2/security/code_security/iac_custom_rules/validate` before you create the rule.
    /// The request returns `409` when a rule with the same ID exists.
    pub async fn create_security_ia_c_custom_rule_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityIaCCustomRuleCreateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityIaCCustomRuleResponse>,
        datadog::Error<CreateSecurityIaCCustomRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_security_ia_c_custom_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.create_security_ia_c_custom_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules",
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityIaCCustomRuleResponse>(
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
            let local_entity: Option<CreateSecurityIaCCustomRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a custom IaC (Infrastructure as Code) rule and all its revisions.
    /// Scans stop running the rule.
    /// The deletion is permanent.
    /// To stop a rule and keep it, unpublish it with `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}/publish`.
    pub async fn delete_security_ia_c_custom_rule(
        &self,
        rule_id: String,
    ) -> Result<(), datadog::Error<DeleteSecurityIaCCustomRuleError>> {
        match self
            .delete_security_ia_c_custom_rule_with_http_info(rule_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a custom IaC (Infrastructure as Code) rule and all its revisions.
    /// Scans stop running the rule.
    /// The deletion is permanent.
    /// To stop a rule and keep it, unpublish it with `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}/publish`.
    pub async fn delete_security_ia_c_custom_rule_with_http_info(
        &self,
        rule_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteSecurityIaCCustomRuleError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_security_ia_c_custom_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.delete_security_ia_c_custom_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules/{rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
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
            let local_entity: Option<DeleteSecurityIaCCustomRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get a custom IaC (Infrastructure as Code) rule and its current revision.
    /// Use `GET /api/v2/security/code_security/iac_custom_rules` to search rules.
    /// Use `GET /api/v2/security/code_security/iac_custom_rules/{rule_id}/revisions` to get the previous revisions.
    pub async fn get_security_ia_c_custom_rule(
        &self,
        rule_id: String,
    ) -> Result<
        crate::datadogV2::model::SecurityIaCCustomRuleResponse,
        datadog::Error<GetSecurityIaCCustomRuleError>,
    > {
        match self
            .get_security_ia_c_custom_rule_with_http_info(rule_id)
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

    /// Get a custom IaC (Infrastructure as Code) rule and its current revision.
    /// Use `GET /api/v2/security/code_security/iac_custom_rules` to search rules.
    /// Use `GET /api/v2/security/code_security/iac_custom_rules/{rule_id}/revisions` to get the previous revisions.
    pub async fn get_security_ia_c_custom_rule_with_http_info(
        &self,
        rule_id: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityIaCCustomRuleResponse>,
        datadog::Error<GetSecurityIaCCustomRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_security_ia_c_custom_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.get_security_ia_c_custom_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules/{rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityIaCCustomRuleResponse>(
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
            let local_entity: Option<GetSecurityIaCCustomRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the stored revisions of a custom IaC (Infrastructure as Code) rule, newest first.
    /// Each create, update, and publication change stores one revision.
    /// Results are paginated with `page[size]` and `page[number]`.
    /// `meta.page.total_filtered_count` is the number of revisions of the rule, across all pages.
    /// Revisions show only the fields that the API exposes.
    /// To restore the exposed fields of a revision, send them to
    /// `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}`:
    /// the fields that the API doesn't expose (overrides, framework associations, aggregation, and test files)
    /// keep their current values,
    /// and a `sample_file` replaces all the test files of the rule.
    /// There is no operation that restores a whole revision.
    pub async fn list_security_ia_c_custom_rule_revisions(
        &self,
        rule_id: String,
        params: ListSecurityIaCCustomRuleRevisionsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityIaCCustomRuleRevisionsResponse,
        datadog::Error<ListSecurityIaCCustomRuleRevisionsError>,
    > {
        match self
            .list_security_ia_c_custom_rule_revisions_with_http_info(rule_id, params)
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

    /// List the stored revisions of a custom IaC (Infrastructure as Code) rule, newest first.
    /// Each create, update, and publication change stores one revision.
    /// Results are paginated with `page[size]` and `page[number]`.
    /// `meta.page.total_filtered_count` is the number of revisions of the rule, across all pages.
    /// Revisions show only the fields that the API exposes.
    /// To restore the exposed fields of a revision, send them to
    /// `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}`:
    /// the fields that the API doesn't expose (overrides, framework associations, aggregation, and test files)
    /// keep their current values,
    /// and a `sample_file` replaces all the test files of the rule.
    /// There is no operation that restores a whole revision.
    pub async fn list_security_ia_c_custom_rule_revisions_with_http_info(
        &self,
        rule_id: String,
        params: ListSecurityIaCCustomRuleRevisionsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityIaCCustomRuleRevisionsResponse>,
        datadog::Error<ListSecurityIaCCustomRuleRevisionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_ia_c_custom_rule_revisions";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_ia_c_custom_rule_revisions' is not enabled"
                    .to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_number = params.page_number;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules/{rule_id}/revisions",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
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
                crate::datadogV2::model::SecurityIaCCustomRuleRevisionsResponse,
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
            let local_entity: Option<ListSecurityIaCCustomRuleRevisionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List the custom IaC (Infrastructure as Code) rules of your organization, with the current revision of each rule.
    /// The list doesn't include the Datadog default rules.
    /// Use this operation to search rules, and `GET /api/v2/security/code_security/iac_custom_rules/{rule_id}` to get a rule by ID.
    /// Results are sorted by rule ID and paginated with `page[size]` and `page[number]`.
    /// `meta.page.total_filtered_count` is the number of rules that match the filters, across all pages.
    pub async fn list_security_ia_c_custom_rules(
        &self,
        params: ListSecurityIaCCustomRulesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::SecurityIaCCustomRulesResponse,
        datadog::Error<ListSecurityIaCCustomRulesError>,
    > {
        match self
            .list_security_ia_c_custom_rules_with_http_info(params)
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

    /// List the custom IaC (Infrastructure as Code) rules of your organization, with the current revision of each rule.
    /// The list doesn't include the Datadog default rules.
    /// Use this operation to search rules, and `GET /api/v2/security/code_security/iac_custom_rules/{rule_id}` to get a rule by ID.
    /// Results are sorted by rule ID and paginated with `page[size]` and `page[number]`.
    /// `meta.page.total_filtered_count` is the number of rules that match the filters, across all pages.
    pub async fn list_security_ia_c_custom_rules_with_http_info(
        &self,
        params: ListSecurityIaCCustomRulesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityIaCCustomRulesResponse>,
        datadog::Error<ListSecurityIaCCustomRulesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_security_ia_c_custom_rules";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.list_security_ia_c_custom_rules' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_number = params.page_number;
        let filter_platform = params.filter_platform;
        let filter_provider = params.filter_provider;
        let filter_is_published = params.filter_is_published;
        let filter_query = params.filter_query;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_platform {
            local_req_builder =
                local_req_builder.query(&[("filter[platform]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_provider {
            local_req_builder =
                local_req_builder.query(&[("filter[provider]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_is_published {
            local_req_builder = local_req_builder
                .query(&[("filter[is_published]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityIaCCustomRulesResponse>(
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
            let local_entity: Option<ListSecurityIaCCustomRulesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Publish a custom IaC (Infrastructure as Code) rule so that scans run it, or unpublish it so that scans skip it.
    /// Set `is_published` to `true` to publish, and to `false` to unpublish.
    /// Before it publishes the rule, the API compiles its Rego.
    /// If compilation fails, the request returns `400` with the errors in `detail` and stores nothing.
    /// A rule whose `platform` doesn't support custom rules can't be published.
    /// First, set a supported `platform` with `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}`.
    /// The operation stores a new revision only when the publication state changes.
    /// A request that doesn't change the state returns the rule unchanged.
    /// The request returns `409` when the body `id` doesn't match the `rule_id` path parameter,
    /// or when another request changes the rule at the same time. In that case, get the rule again and retry.
    pub async fn publish_security_ia_c_custom_rule(
        &self,
        rule_id: String,
        body: crate::datadogV2::model::SecurityIaCCustomRulePublishRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityIaCCustomRuleResponse,
        datadog::Error<PublishSecurityIaCCustomRuleError>,
    > {
        match self
            .publish_security_ia_c_custom_rule_with_http_info(rule_id, body)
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

    /// Publish a custom IaC (Infrastructure as Code) rule so that scans run it, or unpublish it so that scans skip it.
    /// Set `is_published` to `true` to publish, and to `false` to unpublish.
    /// Before it publishes the rule, the API compiles its Rego.
    /// If compilation fails, the request returns `400` with the errors in `detail` and stores nothing.
    /// A rule whose `platform` doesn't support custom rules can't be published.
    /// First, set a supported `platform` with `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}`.
    /// The operation stores a new revision only when the publication state changes.
    /// A request that doesn't change the state returns the rule unchanged.
    /// The request returns `409` when the body `id` doesn't match the `rule_id` path parameter,
    /// or when another request changes the rule at the same time. In that case, get the rule again and retry.
    pub async fn publish_security_ia_c_custom_rule_with_http_info(
        &self,
        rule_id: String,
        body: crate::datadogV2::model::SecurityIaCCustomRulePublishRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityIaCCustomRuleResponse>,
        datadog::Error<PublishSecurityIaCCustomRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.publish_security_ia_c_custom_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.publish_security_ia_c_custom_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules/{rule_id}/publish",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityIaCCustomRuleResponse>(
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
            let local_entity: Option<PublishSecurityIaCCustomRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update a custom IaC (Infrastructure as Code) rule by storing a new revision.
    /// The request sets only the fields that the API exposes.
    /// Attributes that the request omits keep their current values, and so do the fields that the API doesn't
    /// expose: overrides, framework associations, aggregation, and test files.
    /// A `sample_file` replaces all the test files of the rule with that one sample.
    /// Set `provider`, `cwe_id`, or `sample_file` to an empty string to remove it.
    /// The new revision runs in scans when the rule is published.
    /// When the new revision is published, the API compiles its Rego first.
    /// If compilation fails, the request returns `400` with the errors in `detail` and stores nothing.
    /// A published rule whose `platform` doesn't support custom rules can't be updated or published.
    /// Unpublish it first, or set a supported `platform` in the same request.
    /// To change only the publication state, use `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}/publish`.
    /// The request returns `409` when the body `id` doesn't match the `rule_id` path parameter,
    /// or when another request changes the rule at the same time. In that case, get the rule again and retry.
    pub async fn update_security_ia_c_custom_rule(
        &self,
        rule_id: String,
        body: crate::datadogV2::model::SecurityIaCCustomRuleUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityIaCCustomRuleResponse,
        datadog::Error<UpdateSecurityIaCCustomRuleError>,
    > {
        match self
            .update_security_ia_c_custom_rule_with_http_info(rule_id, body)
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

    /// Update a custom IaC (Infrastructure as Code) rule by storing a new revision.
    /// The request sets only the fields that the API exposes.
    /// Attributes that the request omits keep their current values, and so do the fields that the API doesn't
    /// expose: overrides, framework associations, aggregation, and test files.
    /// A `sample_file` replaces all the test files of the rule with that one sample.
    /// Set `provider`, `cwe_id`, or `sample_file` to an empty string to remove it.
    /// The new revision runs in scans when the rule is published.
    /// When the new revision is published, the API compiles its Rego first.
    /// If compilation fails, the request returns `400` with the errors in `detail` and stores nothing.
    /// A published rule whose `platform` doesn't support custom rules can't be updated or published.
    /// Unpublish it first, or set a supported `platform` in the same request.
    /// To change only the publication state, use `PATCH /api/v2/security/code_security/iac_custom_rules/{rule_id}/publish`.
    /// The request returns `409` when the body `id` doesn't match the `rule_id` path parameter,
    /// or when another request changes the rule at the same time. In that case, get the rule again and retry.
    pub async fn update_security_ia_c_custom_rule_with_http_info(
        &self,
        rule_id: String,
        body: crate::datadogV2::model::SecurityIaCCustomRuleUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityIaCCustomRuleResponse>,
        datadog::Error<UpdateSecurityIaCCustomRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_security_ia_c_custom_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.update_security_ia_c_custom_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules/{rule_id}",
            local_configuration.get_operation_host(local_operation_id),
            rule_id = datadog::urlencode(rule_id)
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
            match serde_json::from_str::<crate::datadogV2::model::SecurityIaCCustomRuleResponse>(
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
            let local_entity: Option<UpdateSecurityIaCCustomRuleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Compile a Rego rule for an IaC (Infrastructure as Code) platform.
    /// When the request has a `sample_file`, the operation also runs the rule on that file and returns what it detects.
    /// This operation doesn't store anything, so use it to check a rule before you create or update it.
    /// `is_valid` is `true` when the rule compiles and runs without errors.
    /// An empty `findings` list with a `sample_file` means that the rule matches nothing in that file.
    /// When the scanner doesn't finish within 30 seconds, the operation returns `200` with `is_valid` set to `false`
    /// and an entry in `errors` whose `code` is `scanner_timeout`.
    pub async fn validate_security_ia_c_custom_rule(
        &self,
        body: crate::datadogV2::model::SecurityIaCCustomRuleValidationRequest,
    ) -> Result<
        crate::datadogV2::model::SecurityIaCCustomRuleValidationResponse,
        datadog::Error<ValidateSecurityIaCCustomRuleError>,
    > {
        match self
            .validate_security_ia_c_custom_rule_with_http_info(body)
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

    /// Compile a Rego rule for an IaC (Infrastructure as Code) platform.
    /// When the request has a `sample_file`, the operation also runs the rule on that file and returns what it detects.
    /// This operation doesn't store anything, so use it to check a rule before you create or update it.
    /// `is_valid` is `true` when the rule compiles and runs without errors.
    /// An empty `findings` list with a `sample_file` means that the rule matches nothing in that file.
    /// When the scanner doesn't finish within 30 seconds, the operation returns `200` with `is_valid` set to `false`
    /// and an entry in `errors` whose `code` is `scanner_timeout`.
    pub async fn validate_security_ia_c_custom_rule_with_http_info(
        &self,
        body: crate::datadogV2::model::SecurityIaCCustomRuleValidationRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SecurityIaCCustomRuleValidationResponse>,
        datadog::Error<ValidateSecurityIaCCustomRuleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.validate_security_ia_c_custom_rule";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.validate_security_ia_c_custom_rule' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/security/code_security/iac_custom_rules/validate",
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
                crate::datadogV2::model::SecurityIaCCustomRuleValidationResponse,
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
            let local_entity: Option<ValidateSecurityIaCCustomRuleError> =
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
