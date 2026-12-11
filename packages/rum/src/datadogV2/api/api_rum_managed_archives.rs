// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

/// ListRUMArchiveConfigsOptionalParams is a struct for passing parameters to the method [`RUMManagedArchivesAPI::list_rum_archive_configs`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListRUMArchiveConfigsOptionalParams {
    /// Page number.
    pub page_number: Option<i32>,
    /// Configurations per page.
    pub page_size: Option<i32>,
}

impl ListRUMArchiveConfigsOptionalParams {
    /// Page number.
    pub fn page_number(mut self, value: i32) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Configurations per page.
    pub fn page_size(mut self, value: i32) -> Self {
        self.page_size = Some(value);
        self
    }
}

/// DeleteRUMArchiveConfigError is a struct for typed errors of method [`RUMManagedArchivesAPI::delete_rum_archive_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteRUMArchiveConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    RumManagedArchiveErrorResponse(crate::datadogV2::model::RumManagedArchiveErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetRUMArchiveConfigError is a struct for typed errors of method [`RUMManagedArchivesAPI::get_rum_archive_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetRUMArchiveConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    RumManagedArchiveErrorResponse(crate::datadogV2::model::RumManagedArchiveErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListRUMArchiveConfigsError is a struct for typed errors of method [`RUMManagedArchivesAPI::list_rum_archive_configs`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListRUMArchiveConfigsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    RumManagedArchiveErrorResponse(crate::datadogV2::model::RumManagedArchiveErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateRUMArchiveConfigError is a struct for typed errors of method [`RUMManagedArchivesAPI::update_rum_archive_config`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateRUMArchiveConfigError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    RumManagedArchiveErrorResponse(crate::datadogV2::model::RumManagedArchiveErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Configure Managed Archives for RUM applications. Your organization must have Managed Archives enabled.
///
/// Requires `rum_rehydration_filter_read` to list or get configurations, or `rum_rehydration_filter_write` to create, update, or delete them.
#[derive(Debug, Clone)]
pub struct RUMManagedArchivesAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for RUMManagedArchivesAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl RUMManagedArchivesAPI {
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

    /// Delete the archive configuration for a RUM application. Archived and recovered session data is not deleted.
    pub async fn delete_rum_archive_config(
        &self,
        app_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<DeleteRUMArchiveConfigError>> {
        match self.delete_rum_archive_config_with_http_info(app_id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete the archive configuration for a RUM application. Archived and recovered session data is not deleted.
    pub async fn delete_rum_archive_config_with_http_info(
        &self,
        app_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteRUMArchiveConfigError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_rum_archive_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/config/archive/{app_id}",
            local_configuration.get_operation_host(local_operation_id),
            app_id = datadog::urlencode(app_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::DELETE, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent("rum", option_env!("CARGO_PKG_VERSION").unwrap_or("?"))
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
            let local_entity: Option<DeleteRUMArchiveConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the archive configuration for a RUM application.
    pub async fn get_rum_archive_config(
        &self,
        app_id: uuid::Uuid,
    ) -> Result<
        crate::datadogV2::model::RumArchiveConfigResponse,
        datadog::Error<GetRUMArchiveConfigError>,
    > {
        match self.get_rum_archive_config_with_http_info(app_id).await {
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

    /// Get the archive configuration for a RUM application.
    pub async fn get_rum_archive_config_with_http_info(
        &self,
        app_id: uuid::Uuid,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RumArchiveConfigResponse>,
        datadog::Error<GetRUMArchiveConfigError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_rum_archive_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/config/archive/{app_id}",
            local_configuration.get_operation_host(local_operation_id),
            app_id = datadog::urlencode(app_id.to_string())
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent("rum", option_env!("CARGO_PKG_VERSION").unwrap_or("?"))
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
            match serde_json::from_str::<crate::datadogV2::model::RumArchiveConfigResponse>(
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
            let local_entity: Option<GetRUMArchiveConfigError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get the list of archive configurations for your organization.
    pub async fn list_rum_archive_configs(
        &self,
        params: ListRUMArchiveConfigsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::RumArchiveConfigListResponse,
        datadog::Error<ListRUMArchiveConfigsError>,
    > {
        match self.list_rum_archive_configs_with_http_info(params).await {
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

    /// Get the list of archive configurations for your organization.
    pub async fn list_rum_archive_configs_with_http_info(
        &self,
        params: ListRUMArchiveConfigsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RumArchiveConfigListResponse>,
        datadog::Error<ListRUMArchiveConfigsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_rum_archive_configs";

        // unbox and build optional parameters
        let page_number = params.page_number;
        let page_size = params.page_size;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/config/archive",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = page_number {
            local_req_builder =
                local_req_builder.query(&[("page[number]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_size {
            local_req_builder =
                local_req_builder.query(&[("page[size]", &local_query_param.to_string())]);
        };

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent("rum", option_env!("CARGO_PKG_VERSION").unwrap_or("?"))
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
            match serde_json::from_str::<crate::datadogV2::model::RumArchiveConfigListResponse>(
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
            let local_entity: Option<ListRUMArchiveConfigsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Create or update the archive configuration for a RUM application. The application ID in the path must match `data.id`. Disabling archiving does not delete archived sessions.
    pub async fn update_rum_archive_config(
        &self,
        app_id: uuid::Uuid,
        body: crate::datadogV2::model::RumArchiveConfigUpsertRequest,
    ) -> Result<
        crate::datadogV2::model::RumArchiveConfigResponse,
        datadog::Error<UpdateRUMArchiveConfigError>,
    > {
        match self
            .update_rum_archive_config_with_http_info(app_id, body)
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

    /// Create or update the archive configuration for a RUM application. The application ID in the path must match `data.id`. Disabling archiving does not delete archived sessions.
    pub async fn update_rum_archive_config_with_http_info(
        &self,
        app_id: uuid::Uuid,
        body: crate::datadogV2::model::RumArchiveConfigUpsertRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::RumArchiveConfigResponse>,
        datadog::Error<UpdateRUMArchiveConfigError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_rum_archive_config";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/rum/config/archive/{app_id}",
            local_configuration.get_operation_host(local_operation_id),
            app_id = datadog::urlencode(app_id.to_string())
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
                .package_user_agent("rum", option_env!("CARGO_PKG_VERSION").unwrap_or("?"))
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
            match serde_json::from_str::<crate::datadogV2::model::RumArchiveConfigResponse>(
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
            let local_entity: Option<UpdateRUMArchiveConfigError> =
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
