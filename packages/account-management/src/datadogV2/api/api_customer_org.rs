// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use log::warn;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

/// DisableCustomerOrgError is a struct for typed errors of method [`CustomerOrgAPI::disable_customer_org`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DisableCustomerOrgError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Programmatic management of a customer's Datadog organization. Use this API to perform
/// self-service organization lifecycle actions such as disabling the authenticated org.
#[derive(Debug, Clone)]
pub struct CustomerOrgAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for CustomerOrgAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl CustomerOrgAPI {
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

    /// Disable the Datadog organization associated with the authenticated user or API key.
    /// The request body uses JSON:API format. If `org_uuid` is supplied, it must match
    /// the authenticated org or the request is rejected. Successful calls disable the org
    /// and return the resulting state from the downstream service. Requires the
    /// `org_management` permission.
    ///
    /// **Limitations**:
    ///
    /// - **Organization age**: Only organizations created within the last 10 days can be disabled
    ///   through this endpoint. This restriction is a safeguard against accidentally disabling
    ///   long-running organizations. Attempting to disable an older organization returns a `403 Forbidden`.
    /// - **Feature flag**: The feature flag `org_disable_self_service_enabled` must be enabled for the
    ///   target organization or one of its ancestor organizations. Contact
    ///   [Datadog support](<https://docs.datadoghq.com/help/>) to enable this for your organization.
    ///   Requests for organizations without this flag return a `403 Forbidden`.
    /// - **Already-disabled organizations**: If the target organization is already disabled, the request
    ///   returns a `409 Conflict`.
    pub async fn disable_customer_org(
        &self,
        body: crate::datadogV2::model::CustomerOrgDisableRequest,
    ) -> Result<
        crate::datadogV2::model::CustomerOrgDisableResponse,
        datadog::Error<DisableCustomerOrgError>,
    > {
        match self.disable_customer_org_with_http_info(body).await {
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

    /// Disable the Datadog organization associated with the authenticated user or API key.
    /// The request body uses JSON:API format. If `org_uuid` is supplied, it must match
    /// the authenticated org or the request is rejected. Successful calls disable the org
    /// and return the resulting state from the downstream service. Requires the
    /// `org_management` permission.
    ///
    /// **Limitations**:
    ///
    /// - **Organization age**: Only organizations created within the last 10 days can be disabled
    ///   through this endpoint. This restriction is a safeguard against accidentally disabling
    ///   long-running organizations. Attempting to disable an older organization returns a `403 Forbidden`.
    /// - **Feature flag**: The feature flag `org_disable_self_service_enabled` must be enabled for the
    ///   target organization or one of its ancestor organizations. Contact
    ///   [Datadog support](<https://docs.datadoghq.com/help/>) to enable this for your organization.
    ///   Requests for organizations without this flag return a `403 Forbidden`.
    /// - **Already-disabled organizations**: If the target organization is already disabled, the request
    ///   returns a `409 Conflict`.
    pub async fn disable_customer_org_with_http_info(
        &self,
        body: crate::datadogV2::model::CustomerOrgDisableRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CustomerOrgDisableResponse>,
        datadog::Error<DisableCustomerOrgError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.disable_customer_org";
        if local_configuration.is_unstable_operation_enabled(local_operation_id) {
            warn!("Using unstable operation {local_operation_id}");
        } else {
            let local_error = datadog::UnstableOperationDisabledError {
                msg: "Operation 'v2.disable_customer_org' is not enabled".to_string(),
            };
            return Err(datadog::Error::UnstableOperationDisabledError(local_error));
        }

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/org/disable",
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
                .package_user_agent(
                    "account-management",
                    option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
                )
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
            match serde_json::from_str::<crate::datadogV2::model::CustomerOrgDisableResponse>(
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
            let local_entity: Option<DisableCustomerOrgError> =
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
