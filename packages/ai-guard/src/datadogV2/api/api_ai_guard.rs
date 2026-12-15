// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

/// EvaluateAIGuardRequestError is a struct for typed errors of method [`AIGuardAPI::evaluate_ai_guard_request`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EvaluateAIGuardRequestError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Evaluate LLM interactions for security threats such as prompt injection and jailbreak attempts.
#[derive(Debug, Clone)]
pub struct AIGuardAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for AIGuardAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl AIGuardAPI {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config(config: datadog::Configuration) -> Self {
        let client = datadog::build_client(&config);

        Self { config, client }
    }

    pub fn with_client_and_config(
        config: datadog::Configuration,
        client: reqwest_middleware::ClientWithMiddleware,
    ) -> Self {
        Self { config, client }
    }

    /// Analyzes a conversation for security threats such as prompt injection,
    /// jailbreak attempts, and other AI-specific attacks. Returns an action
    /// recommendation (`ALLOW`, `DENY`, or `ABORT`) along with the detected threat
    /// tags and their confidence scores.
    /// AI Guard must be activated for the organization, and the calling user or
    /// application key requires the `ai_guard_evaluate` permission. The action is a
    /// recommendation for the caller to enforce: ALLOW permits the interaction,
    /// DENY blocks the interaction, and ABORT terminates the workflow.
    /// This endpoint is rate limited to `700` requests per minute per organization.
    /// Organization token limits can also result in a 429 response.
    /// Malformed messages return a 400 response. Requests exceeding the raw-input
    /// limit of 1,000,000 tokens return a 413 response; this limit applies to the
    /// input context, not only the size of the HTTP request body.
    pub async fn evaluate_ai_guard_request(
        &self,
        body: crate::datadogV2::model::AIGuardEvaluateRequest,
    ) -> Result<
        crate::datadogV2::model::AIGuardEvaluateResponse,
        datadog::Error<EvaluateAIGuardRequestError>,
    > {
        match self.evaluate_ai_guard_request_with_http_info(body).await {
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

    /// Analyzes a conversation for security threats such as prompt injection,
    /// jailbreak attempts, and other AI-specific attacks. Returns an action
    /// recommendation (`ALLOW`, `DENY`, or `ABORT`) along with the detected threat
    /// tags and their confidence scores.
    /// AI Guard must be activated for the organization, and the calling user or
    /// application key requires the `ai_guard_evaluate` permission. The action is a
    /// recommendation for the caller to enforce: ALLOW permits the interaction,
    /// DENY blocks the interaction, and ABORT terminates the workflow.
    /// This endpoint is rate limited to `700` requests per minute per organization.
    /// Organization token limits can also result in a 429 response.
    /// Malformed messages return a 400 response. Requests exceeding the raw-input
    /// limit of 1,000,000 tokens return a 413 response; this limit applies to the
    /// input context, not only the size of the HTTP request body.
    pub async fn evaluate_ai_guard_request_with_http_info(
        &self,
        body: crate::datadogV2::model::AIGuardEvaluateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::AIGuardEvaluateResponse>,
        datadog::Error<EvaluateAIGuardRequestError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.evaluate_ai_guard_request";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.evaluate_ai_guard_request' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/ai-guard/evaluate",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent("ai-guard", option_env!("CARGO_PKG_VERSION").unwrap_or("?"))
                .as_str(),
        ) {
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
            match datadog::encode_body(headers.get("Content-Encoding"), ser.into_inner()) {
                Ok(buf) => local_req_builder = local_req_builder.body(buf),
                Err(e) => return Err(datadog::Error::Io(e)),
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
            match serde_json::from_str::<crate::datadogV2::model::AIGuardEvaluateResponse>(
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
            let local_entity: Option<EvaluateAIGuardRequestError> =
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
