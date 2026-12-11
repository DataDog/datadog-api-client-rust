// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

/// CreateWebhooksIntegrationError is a struct for typed errors of method [`WebhooksIntegrationAPI::create_webhooks_integration`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateWebhooksIntegrationError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateWebhooksIntegrationCustomVariableError is a struct for typed errors of method [`WebhooksIntegrationAPI::create_webhooks_integration_custom_variable`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateWebhooksIntegrationCustomVariableError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteWebhooksIntegrationError is a struct for typed errors of method [`WebhooksIntegrationAPI::delete_webhooks_integration`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteWebhooksIntegrationError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteWebhooksIntegrationCustomVariableError is a struct for typed errors of method [`WebhooksIntegrationAPI::delete_webhooks_integration_custom_variable`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteWebhooksIntegrationCustomVariableError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetWebhooksIntegrationError is a struct for typed errors of method [`WebhooksIntegrationAPI::get_webhooks_integration`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWebhooksIntegrationError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetWebhooksIntegrationCustomVariableError is a struct for typed errors of method [`WebhooksIntegrationAPI::get_webhooks_integration_custom_variable`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetWebhooksIntegrationCustomVariableError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateWebhooksIntegrationError is a struct for typed errors of method [`WebhooksIntegrationAPI::update_webhooks_integration`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateWebhooksIntegrationError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateWebhooksIntegrationCustomVariableError is a struct for typed errors of method [`WebhooksIntegrationAPI::update_webhooks_integration_custom_variable`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateWebhooksIntegrationCustomVariableError {
    APIErrorResponse(crate::datadogV1::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV1::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Configure your Datadog-Webhooks integration directly through the Datadog API.
/// See the [Webhooks integration page](<https://docs.datadoghq.com/integrations/webhooks>) for more information.
#[derive(Debug, Clone)]
pub struct WebhooksIntegrationAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for WebhooksIntegrationAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl WebhooksIntegrationAPI {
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

    /// Creates an endpoint with the name `<WEBHOOK_NAME>`.
    pub async fn create_webhooks_integration(
        &self,
        body: crate::datadogV1::model::WebhooksIntegration,
    ) -> Result<
        crate::datadogV1::model::WebhooksIntegration,
        datadog::Error<CreateWebhooksIntegrationError>,
    > {
        match self.create_webhooks_integration_with_http_info(body).await {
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

    /// Creates an endpoint with the name `<WEBHOOK_NAME>`.
    pub async fn create_webhooks_integration_with_http_info(
        &self,
        body: crate::datadogV1::model::WebhooksIntegration,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV1::model::WebhooksIntegration>,
        datadog::Error<CreateWebhooksIntegrationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.create_webhooks_integration";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/webhooks",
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
                    "integrations",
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
            match serde_json::from_str::<crate::datadogV1::model::WebhooksIntegration>(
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
            let local_entity: Option<CreateWebhooksIntegrationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Creates an endpoint with the name `<CUSTOM_VARIABLE_NAME>`.
    pub async fn create_webhooks_integration_custom_variable(
        &self,
        body: crate::datadogV1::model::WebhooksIntegrationCustomVariable,
    ) -> Result<
        crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
        datadog::Error<CreateWebhooksIntegrationCustomVariableError>,
    > {
        match self
            .create_webhooks_integration_custom_variable_with_http_info(body)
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

    /// Creates an endpoint with the name `<CUSTOM_VARIABLE_NAME>`.
    pub async fn create_webhooks_integration_custom_variable_with_http_info(
        &self,
        body: crate::datadogV1::model::WebhooksIntegrationCustomVariable,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
        >,
        datadog::Error<CreateWebhooksIntegrationCustomVariableError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.create_webhooks_integration_custom_variable";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/custom-variables",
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
                    "integrations",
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
            match serde_json::from_str::<
                crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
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
            let local_entity: Option<CreateWebhooksIntegrationCustomVariableError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes the endpoint with the name `<WEBHOOK NAME>`. This action cannot be undone.
    pub async fn delete_webhooks_integration(
        &self,
        webhook_name: String,
    ) -> Result<(), datadog::Error<DeleteWebhooksIntegrationError>> {
        match self
            .delete_webhooks_integration_with_http_info(webhook_name)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Deletes the endpoint with the name `<WEBHOOK NAME>`. This action cannot be undone.
    pub async fn delete_webhooks_integration_with_http_info(
        &self,
        webhook_name: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteWebhooksIntegrationError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v1.delete_webhooks_integration";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/webhooks/{webhook_name}",
            local_configuration.get_operation_host(local_operation_id),
            webhook_name = datadog::urlencode(webhook_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "integrations",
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
            let local_entity: Option<DeleteWebhooksIntegrationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Deletes the endpoint with the name `<CUSTOM_VARIABLE_NAME>`.
    pub async fn delete_webhooks_integration_custom_variable(
        &self,
        custom_variable_name: String,
    ) -> Result<(), datadog::Error<DeleteWebhooksIntegrationCustomVariableError>> {
        match self
            .delete_webhooks_integration_custom_variable_with_http_info(custom_variable_name)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Deletes the endpoint with the name `<CUSTOM_VARIABLE_NAME>`.
    pub async fn delete_webhooks_integration_custom_variable_with_http_info(
        &self,
        custom_variable_name: String,
    ) -> Result<
        datadog::ResponseContent<()>,
        datadog::Error<DeleteWebhooksIntegrationCustomVariableError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.delete_webhooks_integration_custom_variable";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/custom-variables/{custom_variable_name}",
            local_configuration.get_operation_host(local_operation_id),
            custom_variable_name = datadog::urlencode(custom_variable_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "integrations",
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
            let local_entity: Option<DeleteWebhooksIntegrationCustomVariableError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Gets the content of the webhook with the name `<WEBHOOK_NAME>`.
    pub async fn get_webhooks_integration(
        &self,
        webhook_name: String,
    ) -> Result<
        crate::datadogV1::model::WebhooksIntegration,
        datadog::Error<GetWebhooksIntegrationError>,
    > {
        match self
            .get_webhooks_integration_with_http_info(webhook_name)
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

    /// Gets the content of the webhook with the name `<WEBHOOK_NAME>`.
    pub async fn get_webhooks_integration_with_http_info(
        &self,
        webhook_name: String,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV1::model::WebhooksIntegration>,
        datadog::Error<GetWebhooksIntegrationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.get_webhooks_integration";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/webhooks/{webhook_name}",
            local_configuration.get_operation_host(local_operation_id),
            webhook_name = datadog::urlencode(webhook_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "integrations",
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

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<crate::datadogV1::model::WebhooksIntegration>(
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
            let local_entity: Option<GetWebhooksIntegrationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Shows the content of the custom variable with the name `<CUSTOM_VARIABLE_NAME>`.
    ///
    /// If the custom variable is secret, the value does not return in the
    /// response payload.
    pub async fn get_webhooks_integration_custom_variable(
        &self,
        custom_variable_name: String,
    ) -> Result<
        crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
        datadog::Error<GetWebhooksIntegrationCustomVariableError>,
    > {
        match self
            .get_webhooks_integration_custom_variable_with_http_info(custom_variable_name)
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

    /// Shows the content of the custom variable with the name `<CUSTOM_VARIABLE_NAME>`.
    ///
    /// If the custom variable is secret, the value does not return in the
    /// response payload.
    pub async fn get_webhooks_integration_custom_variable_with_http_info(
        &self,
        custom_variable_name: String,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
        >,
        datadog::Error<GetWebhooksIntegrationCustomVariableError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.get_webhooks_integration_custom_variable";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/custom-variables/{custom_variable_name}",
            local_configuration.get_operation_host(local_operation_id),
            custom_variable_name = datadog::urlencode(custom_variable_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "integrations",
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

        local_req_builder = local_req_builder.headers(headers);
        let local_req = local_req_builder.build()?;
        log::debug!("request content: {:?}", local_req.body());
        let local_resp = local_client.execute(local_req).await?;

        let local_status = local_resp.status();
        let local_content = local_resp.text().await?;
        log::debug!("response content: {}", local_content);

        if !local_status.is_client_error() && !local_status.is_server_error() {
            match serde_json::from_str::<
                crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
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
            let local_entity: Option<GetWebhooksIntegrationCustomVariableError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates the endpoint with the name `<WEBHOOK_NAME>`.
    pub async fn update_webhooks_integration(
        &self,
        webhook_name: String,
        body: crate::datadogV1::model::WebhooksIntegrationUpdateRequest,
    ) -> Result<
        crate::datadogV1::model::WebhooksIntegration,
        datadog::Error<UpdateWebhooksIntegrationError>,
    > {
        match self
            .update_webhooks_integration_with_http_info(webhook_name, body)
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

    /// Updates the endpoint with the name `<WEBHOOK_NAME>`.
    pub async fn update_webhooks_integration_with_http_info(
        &self,
        webhook_name: String,
        body: crate::datadogV1::model::WebhooksIntegrationUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV1::model::WebhooksIntegration>,
        datadog::Error<UpdateWebhooksIntegrationError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.update_webhooks_integration";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/webhooks/{webhook_name}",
            local_configuration.get_operation_host(local_operation_id),
            webhook_name = datadog::urlencode(webhook_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "integrations",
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
            match serde_json::from_str::<crate::datadogV1::model::WebhooksIntegration>(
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
            let local_entity: Option<UpdateWebhooksIntegrationError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Updates the endpoint with the name `<CUSTOM_VARIABLE_NAME>`.
    pub async fn update_webhooks_integration_custom_variable(
        &self,
        custom_variable_name: String,
        body: crate::datadogV1::model::WebhooksIntegrationCustomVariableUpdateRequest,
    ) -> Result<
        crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
        datadog::Error<UpdateWebhooksIntegrationCustomVariableError>,
    > {
        match self
            .update_webhooks_integration_custom_variable_with_http_info(custom_variable_name, body)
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

    /// Updates the endpoint with the name `<CUSTOM_VARIABLE_NAME>`.
    pub async fn update_webhooks_integration_custom_variable_with_http_info(
        &self,
        custom_variable_name: String,
        body: crate::datadogV1::model::WebhooksIntegrationCustomVariableUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<
            crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
        >,
        datadog::Error<UpdateWebhooksIntegrationCustomVariableError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v1.update_webhooks_integration_custom_variable";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v1/integration/webhooks/configuration/custom-variables/{custom_variable_name}",
            local_configuration.get_operation_host(local_operation_id),
            custom_variable_name = datadog::urlencode(custom_variable_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PUT, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "integrations",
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
            match serde_json::from_str::<
                crate::datadogV1::model::WebhooksIntegrationCustomVariableResponse,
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
            let local_entity: Option<UpdateWebhooksIntegrationCustomVariableError> =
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
