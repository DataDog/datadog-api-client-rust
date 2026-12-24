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

/// GetActionPlatformBundleOptionalParams is a struct for passing parameters to the method [`ActionPlatformAPI::get_action_platform_bundle`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct GetActionPlatformBundleOptionalParams {
    /// Legacy client selector. The API accepts this unwrapped query parameter.
    pub client: Option<String>,
}

impl GetActionPlatformBundleOptionalParams {
    /// Legacy client selector. The API accepts this unwrapped query parameter.
    pub fn client(mut self, value: String) -> Self {
        self.client = Some(value);
        self
    }
}

/// ListActionConnectionsOptionalParams is a struct for passing parameters to the method [`ActionPlatformAPI::list_action_connections`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListActionConnectionsOptionalParams {
    /// Number of resources per page. Defaults to 50.
    pub page_size: Option<i64>,
    /// Zero-based page number. Defaults to 0.
    pub page_number: Option<i64>,
    /// Integration types to include, such as AWS, HTTP, or RemoteAction.
    pub filter_integration: Option<Vec<String>>,
    /// Comma-separated search terms to match against connections.
    pub filter_search: Option<String>,
    /// Connection tags to filter by.
    pub filter_tags: Option<Vec<String>>,
    /// Connection environment to filter by.
    pub filter_environment: Option<String>,
    /// Connection identifiers to include.
    pub filter_connection_ids: Option<Vec<String>>,
    /// Creator identifiers to include.
    pub filter_creator_ids: Option<Vec<String>>,
    /// Sort fields, such as connection_name or created_at. Prefix a field with `-` for descending order.
    pub sort: Option<Vec<String>>,
    /// Related resources to include in the response.
    pub include: Option<String>,
}

impl ListActionConnectionsOptionalParams {
    /// Number of resources per page. Defaults to 50.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Zero-based page number. Defaults to 0.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Integration types to include, such as AWS, HTTP, or RemoteAction.
    pub fn filter_integration(mut self, value: Vec<String>) -> Self {
        self.filter_integration = Some(value);
        self
    }
    /// Comma-separated search terms to match against connections.
    pub fn filter_search(mut self, value: String) -> Self {
        self.filter_search = Some(value);
        self
    }
    /// Connection tags to filter by.
    pub fn filter_tags(mut self, value: Vec<String>) -> Self {
        self.filter_tags = Some(value);
        self
    }
    /// Connection environment to filter by.
    pub fn filter_environment(mut self, value: String) -> Self {
        self.filter_environment = Some(value);
        self
    }
    /// Connection identifiers to include.
    pub fn filter_connection_ids(mut self, value: Vec<String>) -> Self {
        self.filter_connection_ids = Some(value);
        self
    }
    /// Creator identifiers to include.
    pub fn filter_creator_ids(mut self, value: Vec<String>) -> Self {
        self.filter_creator_ids = Some(value);
        self
    }
    /// Sort fields, such as connection_name or created_at. Prefix a field with `-` for descending order.
    pub fn sort(mut self, value: Vec<String>) -> Self {
        self.sort = Some(value);
        self
    }
    /// Related resources to include in the response.
    pub fn include(mut self, value: String) -> Self {
        self.include = Some(value);
        self
    }
}

/// ListActionPlatformBundlesOptionalParams is a struct for passing parameters to the method [`ActionPlatformAPI::list_action_platform_bundles`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListActionPlatformBundlesOptionalParams {
    /// Legacy client selector. The API accepts this unwrapped query parameter.
    pub client: Option<String>,
    /// Comma-separated integration enum names to include, such as INTEGRATION_AWS.
    pub filter_integrations: Option<String>,
    /// Comma-separated action environments to include, such as aws or azure.
    pub filter_environments: Option<String>,
}

impl ListActionPlatformBundlesOptionalParams {
    /// Legacy client selector. The API accepts this unwrapped query parameter.
    pub fn client(mut self, value: String) -> Self {
        self.client = Some(value);
        self
    }
    /// Comma-separated integration enum names to include, such as INTEGRATION_AWS.
    pub fn filter_integrations(mut self, value: String) -> Self {
        self.filter_integrations = Some(value);
        self
    }
    /// Comma-separated action environments to include, such as aws or azure.
    pub fn filter_environments(mut self, value: String) -> Self {
        self.filter_environments = Some(value);
        self
    }
}

/// ListActionPlatformSavedActionsOptionalParams is a struct for passing parameters to the method [`ActionPlatformAPI::list_action_platform_saved_actions`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListActionPlatformSavedActionsOptionalParams {
    /// Number of resources per page. Defaults to 50.
    pub page_size: Option<i64>,
    /// Zero-based page number. Defaults to 0.
    pub page_number: Option<i64>,
    /// Text to match against saved actions.
    pub filter_search_text_like: Option<String>,
    /// Legacy client selector. The API accepts this unwrapped query parameter.
    pub client: Option<String>,
}

impl ListActionPlatformSavedActionsOptionalParams {
    /// Number of resources per page. Defaults to 50.
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }
    /// Zero-based page number. Defaults to 0.
    pub fn page_number(mut self, value: i64) -> Self {
        self.page_number = Some(value);
        self
    }
    /// Text to match against saved actions.
    pub fn filter_search_text_like(mut self, value: String) -> Self {
        self.filter_search_text_like = Some(value);
        self
    }
    /// Legacy client selector. The API accepts this unwrapped query parameter.
    pub fn client(mut self, value: String) -> Self {
        self.client = Some(value);
        self
    }
}

/// CreateActionPlatformSavedActionError is a struct for typed errors of method [`ActionPlatformAPI::create_action_platform_saved_action`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateActionPlatformSavedActionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// DeleteActionPlatformSavedActionError is a struct for typed errors of method [`ActionPlatformAPI::delete_action_platform_saved_action`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DeleteActionPlatformSavedActionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// GetActionPlatformBundleError is a struct for typed errors of method [`ActionPlatformAPI::get_action_platform_bundle`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GetActionPlatformBundleError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListActionConnectionsError is a struct for typed errors of method [`ActionPlatformAPI::list_action_connections`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListActionConnectionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListActionPlatformBundlesError is a struct for typed errors of method [`ActionPlatformAPI::list_action_platform_bundles`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListActionPlatformBundlesError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListActionPlatformSavedActionsError is a struct for typed errors of method [`ActionPlatformAPI::list_action_platform_saved_actions`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListActionPlatformSavedActionsError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateActionPlatformSavedActionError is a struct for typed errors of method [`ActionPlatformAPI::update_action_platform_saved_action`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateActionPlatformSavedActionError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Manage action connections, saved actions, and catalogs.
#[derive(Debug, Clone)]
pub struct ActionPlatformAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for ActionPlatformAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl ActionPlatformAPI {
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

    /// Create a saved action. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn create_action_platform_saved_action(
        &self,
        body: crate::datadogV2::model::ActionPlatformCreateSavedActionRequest,
    ) -> Result<
        crate::datadogV2::model::ActionPlatformSavedActionResponse,
        datadog::Error<CreateActionPlatformSavedActionError>,
    > {
        match self
            .create_action_platform_saved_action_with_http_info(body)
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

    /// Create a saved action. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn create_action_platform_saved_action_with_http_info(
        &self,
        body: crate::datadogV2::model::ActionPlatformCreateSavedActionRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ActionPlatformSavedActionResponse>,
        datadog::Error<CreateActionPlatformSavedActionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_action_platform_saved_action";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/saved_action",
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
            match serde_json::from_str::<crate::datadogV2::model::ActionPlatformSavedActionResponse>(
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
            let local_entity: Option<CreateActionPlatformSavedActionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Delete a saved action. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn delete_action_platform_saved_action(
        &self,
        saved_action_id: String,
    ) -> Result<(), datadog::Error<DeleteActionPlatformSavedActionError>> {
        match self
            .delete_action_platform_saved_action_with_http_info(saved_action_id)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Delete a saved action. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn delete_action_platform_saved_action_with_http_info(
        &self,
        saved_action_id: String,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<DeleteActionPlatformSavedActionError>>
    {
        let local_configuration = &self.config;
        let local_operation_id = "v2.delete_action_platform_saved_action";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/saved_action/{saved_action_id}",
            local_configuration.get_operation_host(local_operation_id),
            saved_action_id = datadog::urlencode(saved_action_id)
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
            let local_entity: Option<DeleteActionPlatformSavedActionError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Get an action bundle manifest. This API requires a registered application key with Actions API
    /// access enabled. OAuth bearer tokens are not supported by this endpoint.
    pub async fn get_action_platform_bundle(
        &self,
        bundle_name: String,
        params: GetActionPlatformBundleOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ActionPlatformCatalogBundleResponse,
        datadog::Error<GetActionPlatformBundleError>,
    > {
        match self
            .get_action_platform_bundle_with_http_info(bundle_name, params)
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

    /// Get an action bundle manifest. This API requires a registered application key with Actions API
    /// access enabled. OAuth bearer tokens are not supported by this endpoint.
    pub async fn get_action_platform_bundle_with_http_info(
        &self,
        bundle_name: String,
        params: GetActionPlatformBundleOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ActionPlatformCatalogBundleResponse>,
        datadog::Error<GetActionPlatformBundleError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.get_action_platform_bundle";

        // unbox and build optional parameters
        let client = params.client;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/workflow_actions/{bundle_name}",
            local_configuration.get_operation_host(local_operation_id),
            bundle_name = datadog::urlencode(bundle_name)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = client {
            local_req_builder =
                local_req_builder.query(&[("client", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ActionPlatformCatalogBundleResponse>(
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
            let local_entity: Option<GetActionPlatformBundleError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List action connections. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn list_action_connections(
        &self,
        params: ListActionConnectionsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ActionPlatformConnectionsResponse,
        datadog::Error<ListActionConnectionsError>,
    > {
        match self.list_action_connections_with_http_info(params).await {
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

    pub fn list_action_connections_with_pagination(
        &self,
        mut params: ListActionConnectionsOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::ActionPlatformConnection,
            datadog::Error<ListActionConnectionsError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i64 = None;
            if params.page_size.is_none() {
                params.page_size = Some(page_size);
            } else {
                page_size = params.page_size.unwrap().clone();
            }
            if params.page_number.is_none() {
                params.page_number = Some(0);
            }
            loop {
                let resp = self.list_action_connections(params.clone()).await?;

                let r = resp.data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count < page_size as usize {
                    break;
                }
                params.page_number = Some(params.page_number.unwrap() + 1);
            }
        }
    }

    /// List action connections. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn list_action_connections_with_http_info(
        &self,
        params: ListActionConnectionsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ActionPlatformConnectionsResponse>,
        datadog::Error<ListActionConnectionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_action_connections";

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_number = params.page_number;
        let filter_integration = params.filter_integration;
        let filter_search = params.filter_search;
        let filter_tags = params.filter_tags;
        let filter_environment = params.filter_environment;
        let filter_connection_ids = params.filter_connection_ids;
        let filter_creator_ids = params.filter_creator_ids;
        let sort = params.sort;
        let include = params.include;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/actions/connections",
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
        if let Some(ref local) = filter_integration {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[integration]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_search {
            local_req_builder =
                local_req_builder.query(&[("filter[search]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_tags {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[tags]", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = filter_environment {
            local_req_builder =
                local_req_builder.query(&[("filter[environment]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = filter_connection_ids {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[connection_ids]", &param.to_string())]);
            }
        };
        if let Some(ref local) = filter_creator_ids {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("filter[creator_ids]", &param.to_string())]);
            }
        };
        if let Some(ref local) = sort {
            for param in local {
                local_req_builder = local_req_builder.query(&[("sort", &param.to_string())]);
            }
        };
        if let Some(ref local_query_param) = include {
            local_req_builder =
                local_req_builder.query(&[("include", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ActionPlatformConnectionsResponse>(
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
            let local_entity: Option<ListActionConnectionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List action bundles. This API requires a registered application key with Actions API access
    /// enabled. OAuth bearer tokens are not supported by this endpoint.
    pub async fn list_action_platform_bundles(
        &self,
        params: ListActionPlatformBundlesOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ActionPlatformCatalogResponse,
        datadog::Error<ListActionPlatformBundlesError>,
    > {
        match self
            .list_action_platform_bundles_with_http_info(params)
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

    /// List action bundles. This API requires a registered application key with Actions API access
    /// enabled. OAuth bearer tokens are not supported by this endpoint.
    pub async fn list_action_platform_bundles_with_http_info(
        &self,
        params: ListActionPlatformBundlesOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ActionPlatformCatalogResponse>,
        datadog::Error<ListActionPlatformBundlesError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_action_platform_bundles";

        // unbox and build optional parameters
        let client = params.client;
        let filter_integrations = params.filter_integrations;
        let filter_environments = params.filter_environments;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/workflow_actions",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = client {
            local_req_builder =
                local_req_builder.query(&[("client", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_integrations {
            local_req_builder = local_req_builder
                .query(&[("filter[integrations]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_environments {
            local_req_builder = local_req_builder
                .query(&[("filter[environments]", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ActionPlatformCatalogResponse>(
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
            let local_entity: Option<ListActionPlatformBundlesError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List saved actions. This API requires a registered application key with Actions API access enabled.
    pub async fn list_action_platform_saved_actions(
        &self,
        params: ListActionPlatformSavedActionsOptionalParams,
    ) -> Result<
        crate::datadogV2::model::ActionPlatformSavedActionsResponse,
        datadog::Error<ListActionPlatformSavedActionsError>,
    > {
        match self
            .list_action_platform_saved_actions_with_http_info(params)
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

    pub fn list_action_platform_saved_actions_with_pagination(
        &self,
        mut params: ListActionPlatformSavedActionsOptionalParams,
    ) -> impl Stream<
        Item = Result<
            crate::datadogV2::model::ActionPlatformSavedAction,
            datadog::Error<ListActionPlatformSavedActionsError>,
        >,
    > + '_ {
        try_stream! {
            let mut page_size: i64 = None;
            if params.page_size.is_none() {
                params.page_size = Some(page_size);
            } else {
                page_size = params.page_size.unwrap().clone();
            }
            if params.page_number.is_none() {
                params.page_number = Some(0);
            }
            loop {
                let resp = self.list_action_platform_saved_actions(params.clone()).await?;

                let r = resp.data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count < page_size as usize {
                    break;
                }
                params.page_number = Some(params.page_number.unwrap() + 1);
            }
        }
    }

    /// List saved actions. This API requires a registered application key with Actions API access enabled.
    pub async fn list_action_platform_saved_actions_with_http_info(
        &self,
        params: ListActionPlatformSavedActionsOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ActionPlatformSavedActionsResponse>,
        datadog::Error<ListActionPlatformSavedActionsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_action_platform_saved_actions";

        // unbox and build optional parameters
        let page_size = params.page_size;
        let page_number = params.page_number;
        let filter_search_text_like = params.filter_search_text_like;
        let client = params.client;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/saved_action",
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
        if let Some(ref local_query_param) = filter_search_text_like {
            local_req_builder = local_req_builder
                .query(&[("filter[search_text_like]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = client {
            local_req_builder =
                local_req_builder.query(&[("client", &local_query_param.to_string())]);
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
            match serde_json::from_str::<crate::datadogV2::model::ActionPlatformSavedActionsResponse>(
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
            let local_entity: Option<ListActionPlatformSavedActionsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Update a saved action. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn update_action_platform_saved_action(
        &self,
        saved_action_id: String,
        body: crate::datadogV2::model::ActionPlatformUpdateSavedActionRequest,
    ) -> Result<
        crate::datadogV2::model::ActionPlatformSavedActionResponse,
        datadog::Error<UpdateActionPlatformSavedActionError>,
    > {
        match self
            .update_action_platform_saved_action_with_http_info(saved_action_id, body)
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

    /// Update a saved action. This API requires a registered application key with Actions API access
    /// enabled.
    pub async fn update_action_platform_saved_action_with_http_info(
        &self,
        saved_action_id: String,
        body: crate::datadogV2::model::ActionPlatformUpdateSavedActionRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::ActionPlatformSavedActionResponse>,
        datadog::Error<UpdateActionPlatformSavedActionError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_action_platform_saved_action";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/saved_action/{saved_action_id}",
            local_configuration.get_operation_host(local_operation_id),
            saved_action_id = datadog::urlencode(saved_action_id)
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
            match serde_json::from_str::<crate::datadogV2::model::ActionPlatformSavedActionResponse>(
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
            let local_entity: Option<UpdateActionPlatformSavedActionError> =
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
