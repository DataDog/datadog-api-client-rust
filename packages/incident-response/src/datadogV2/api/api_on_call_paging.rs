// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use crate::datadog::{ServerConfiguration, ServerVariable};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// AcknowledgeOnCallPageError is a struct for typed errors of method [`OnCallPagingAPI::acknowledge_on_call_page`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AcknowledgeOnCallPageError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// CreateOnCallPageError is a struct for typed errors of method [`OnCallPagingAPI::create_on_call_page`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreateOnCallPageError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// EscalateOnCallPageError is a struct for typed errors of method [`OnCallPagingAPI::escalate_on_call_page`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EscalateOnCallPageError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// RerouteOnCallPageError is a struct for typed errors of method [`OnCallPagingAPI::reroute_on_call_page`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RerouteOnCallPageError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ResolveOnCallPageError is a struct for typed errors of method [`OnCallPagingAPI::resolve_on_call_page`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResolveOnCallPageError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Trigger and manage [Datadog On-Call](<https://docs.datadoghq.com/service_management/on-call/>)
/// pages directly through the Datadog API.
///
/// **Note**: On-Call Paging endpoints use a dedicated On-Call host for each Datadog site, not your organization's custom subdomain or the `api.` domain. Send all On-Call Paging requests, including requests to create a page, to the On-Call host for your site, such as `navy.oncall.datadoghq.com` for US1. The endpoint URLs on this page show the host for the site you select.
///
/// The host only determines which Datadog site receives the request. Your access token determines which organization the request applies to.
#[derive(Debug, Clone)]
pub struct OnCallPagingAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for OnCallPagingAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl OnCallPagingAPI {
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

    /// Acknowledges an On-Call Page.
    pub async fn acknowledge_on_call_page(
        &self,
        page_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<AcknowledgeOnCallPageError>> {
        match self.acknowledge_on_call_page_with_http_info(page_id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Acknowledges an On-Call Page.
    pub async fn acknowledge_on_call_page_with_http_info(
        &self,
        page_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<AcknowledgeOnCallPageError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.acknowledge_on_call_page";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/on-call/pages/{page_id}/acknowledge",
            local_configuration.get_operation_host_with_servers(local_operation_id, &[
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
            ]), page_id=
            datadog::urlencode(page_id.to_string())
            );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "incident-response",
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
            let local_entity: Option<AcknowledgeOnCallPageError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Trigger a new On-Call Page.
    pub async fn create_on_call_page(
        &self,
        body: crate::datadogV2::model::CreatePageRequest,
    ) -> Result<crate::datadogV2::model::CreatePageResponse, datadog::Error<CreateOnCallPageError>>
    {
        match self.create_on_call_page_with_http_info(body).await {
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

    /// Trigger a new On-Call Page.
    pub async fn create_on_call_page_with_http_info(
        &self,
        body: crate::datadogV2::model::CreatePageRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CreatePageResponse>,
        datadog::Error<CreateOnCallPageError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.create_on_call_page";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/on-call/pages",
            local_configuration.get_operation_host_with_servers(local_operation_id, &[
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
            ]));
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
                    "incident-response",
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
            match serde_json::from_str::<crate::datadogV2::model::CreatePageResponse>(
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
            let local_entity: Option<CreateOnCallPageError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Escalates an On-Call Page.
    pub async fn escalate_on_call_page(
        &self,
        page_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<EscalateOnCallPageError>> {
        match self.escalate_on_call_page_with_http_info(page_id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Escalates an On-Call Page.
    pub async fn escalate_on_call_page_with_http_info(
        &self,
        page_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<EscalateOnCallPageError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.escalate_on_call_page";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/on-call/pages/{page_id}/escalate",
            local_configuration.get_operation_host_with_servers(local_operation_id, &[
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
            ]), page_id=
            datadog::urlencode(page_id.to_string())
            );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "incident-response",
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
            let local_entity: Option<EscalateOnCallPageError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Reroutes an On-Call Page.
    pub async fn reroute_on_call_page(
        &self,
        page_id: uuid::Uuid,
        body: crate::datadogV2::model::RerouteOnCallPageRequest,
    ) -> Result<(), datadog::Error<RerouteOnCallPageError>> {
        match self
            .reroute_on_call_page_with_http_info(page_id, body)
            .await
        {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Reroutes an On-Call Page.
    pub async fn reroute_on_call_page_with_http_info(
        &self,
        page_id: uuid::Uuid,
        body: crate::datadogV2::model::RerouteOnCallPageRequest,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<RerouteOnCallPageError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.reroute_on_call_page";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/on-call/pages/{page_id}/reroute",
            local_configuration.get_operation_host_with_servers(local_operation_id, &[
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
            ]), page_id=
            datadog::urlencode(page_id.to_string())
            );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "incident-response",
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
            Ok(datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: None,
            })
        } else {
            let local_entity: Option<RerouteOnCallPageError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Resolves an On-Call Page.
    pub async fn resolve_on_call_page(
        &self,
        page_id: uuid::Uuid,
    ) -> Result<(), datadog::Error<ResolveOnCallPageError>> {
        match self.resolve_on_call_page_with_http_info(page_id).await {
            Ok(_) => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Resolves an On-Call Page.
    pub async fn resolve_on_call_page_with_http_info(
        &self,
        page_id: uuid::Uuid,
    ) -> Result<datadog::ResponseContent<()>, datadog::Error<ResolveOnCallPageError>> {
        let local_configuration = &self.config;
        let local_operation_id = "v2.resolve_on_call_page";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/on-call/pages/{page_id}/resolve",
            local_configuration.get_operation_host_with_servers(local_operation_id, &[
                ServerConfiguration {
    url: "https://{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The globally available endpoint for On-Call.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "{protocol}://{name}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "name".into(),
            ServerVariable {
                description: "The full DNS name of the On-Call paging endpoint.".into(),
                default_value: "navy.oncall.datadoghq.com".into(),
                enum_values: vec![
                    "lava.oncall.datadoghq.com".into(),
                    "saffron.oncall.datadoghq.com".into(),
                    "navy.oncall.datadoghq.com".into(),
                    "coral.oncall.datadoghq.com".into(),
                    "teal.oncall.datadoghq.com".into(),
                    "beige.oncall.datadoghq.eu".into(),
                    "scarlet.oncall.datadoghq.com".into(),
                ],
            },
        ),
        (
            "protocol".into(),
            ServerVariable {
                description: "The protocol for accessing the API.".into(),
                default_value: "https".into(),
                enum_values: vec![
                ],
            },
        ),
    ]),
},
                ServerConfiguration {
    url: "https://{subdomain}.{site}".into(),
    description: "No description provided".into(),
    variables: HashMap::from([
        (
            "site".into(),
            ServerVariable {
                description: "The Datadog site where the On-Call paging endpoint is deployed.".into(),
                default_value: "datadoghq.com".into(),
                enum_values: vec![
                    "datadoghq.com".into(),
                    "datadoghq.eu".into(),
                ],
            },
        ),
        (
            "subdomain".into(),
            ServerVariable {
                description: "The On-Call paging subdomain.".into(),
                default_value: "navy.oncall".into(),
                enum_values: vec![
                    "lava.oncall".into(),
                    "saffron.oncall".into(),
                    "navy.oncall".into(),
                    "coral.oncall".into(),
                    "teal.oncall".into(),
                    "beige.oncall".into(),
                    "scarlet.oncall".into(),
                ],
            },
        ),
    ]),
},
            ]), page_id=
            datadog::urlencode(page_id.to_string())
            );
        let mut local_req_builder =
            local_client.request(reqwest::Method::POST, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Accept", HeaderValue::from_static("*/*"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "incident-response",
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
            let local_entity: Option<ResolveOnCallPageError> =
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
