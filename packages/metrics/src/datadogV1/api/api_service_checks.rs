// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

/// SubmitServiceCheckError is a struct for typed errors of method [`ServiceChecksAPI::submit_service_check`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SubmitServiceCheckError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// The service check endpoint allows you to post check statuses for use with monitors.
/// Service check messages are limited to 500 characters. If a check is posted with a message
/// containing more than 500 characters, only the first 500 characters are displayed. Messages
/// are limited for checks with a Critical or Warning status, they are dropped for checks with
/// an OK status.
///
/// - [Read more about Service Check monitors][1].
/// - [Read more about Process Check monitors][2].
/// - [Read more about Network monitors][3].
/// - [Read more about Custom Check monitors][4].
/// - [Read more about Service Checks and status codes][5].
///
/// [1]: <https://docs.datadoghq.com/monitors/types/service_check/>
/// [2]: <https://docs.datadoghq.com/monitors/create/types/process_check/?tab=checkalert>
/// [3]: <https://docs.datadoghq.com/monitors/create/types/network/?tab=checkalert>
/// [4]: <https://docs.datadoghq.com/monitors/create/types/custom_check/?tab=checkalert>
/// [5]: <https://docs.datadoghq.com/developers/service_checks/>
#[derive(Debug, Clone)]
pub struct ServiceChecksAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for ServiceChecksAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl ServiceChecksAPI {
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

    /// Submit a list of Service Checks.
    ///
    /// **Notes**:
    /// - A valid API key is required.
    /// - Service checks can be submitted up to 10 minutes in the past.
    pub async fn submit_service_check(
        &self,
        body: Vec<crate::datadogV1::model::ServiceCheck>,
    ) -> Result<
        crate::datadogV1::model::IntakePayloadAccepted,
        datadog::Error<SubmitServiceCheckError>,
    > {
        match self.submit_service_check_with_http_info(body).await {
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

    /// Submit a list of Service Checks.
    ///
    /// **Notes**:
    /// - A valid API key is required.
    /// - Service checks can be submitted up to 10 minutes in the past.
    pub async fn submit_service_check_with_http_info(
        &self,
        body: Vec<crate::datadogV1::model::ServiceCheck>,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV1::model::IntakePayloadAccepted>,
        datadog::Error<SubmitServiceCheckError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.submit_service_check";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/check_run",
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
                .package_user_agent("metrics", option_env!("CARGO_PKG_VERSION").unwrap_or("?"))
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
            match serde_json::from_str::<crate::datadogV1::model::IntakePayloadAccepted>(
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
            let local_entity: Option<SubmitServiceCheckError> =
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
