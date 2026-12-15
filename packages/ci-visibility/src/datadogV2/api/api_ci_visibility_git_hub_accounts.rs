// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use crate::datadog;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};

/// ListCIAppGitHubAccountsError is a struct for typed errors of method [`CIVisibilityGitHubAccountsAPI::list_ci_app_git_hub_accounts`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListCIAppGitHubAccountsError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// UpdateCIAppGitHubAccountError is a struct for typed errors of method [`CIVisibilityGitHubAccountsAPI::update_ci_app_git_hub_account`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UpdateCIAppGitHubAccountError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Manage CI Visibility opt-in status for your GitHub accounts and repositories. See the
/// [CI Visibility GitHub Actions setup page](<https://docs.datadoghq.com/continuous_integration/pipelines/github/>)
/// for more information.
#[derive(Debug, Clone)]
pub struct CIVisibilityGitHubAccountsAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for CIVisibilityGitHubAccountsAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl CIVisibilityGitHubAccountsAPI {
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

    /// Retrieve the list of GitHub accounts (organizations or users) available to this Datadog organization
    /// through its GitHub App installation, along with each account's and repository's CI Visibility opt-in status.
    pub async fn list_ci_app_git_hub_accounts(
        &self,
    ) -> Result<
        crate::datadogV2::model::CIAppGitHubAccountsResponse,
        datadog::Error<ListCIAppGitHubAccountsError>,
    > {
        match self.list_ci_app_git_hub_accounts_with_http_info().await {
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

    /// Retrieve the list of GitHub accounts (organizations or users) available to this Datadog organization
    /// through its GitHub App installation, along with each account's and repository's CI Visibility opt-in status.
    pub async fn list_ci_app_git_hub_accounts_with_http_info(
        &self,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CIAppGitHubAccountsResponse>,
        datadog::Error<ListCIAppGitHubAccountsError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_ci_app_git_hub_accounts";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/ci/github/accounts",
            local_configuration.get_operation_host(local_operation_id)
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
                    "ci-visibility",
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
            match serde_json::from_str::<crate::datadogV2::model::CIAppGitHubAccountsResponse>(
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
            let local_entity: Option<ListCIAppGitHubAccountsError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// Enable or disable CI Visibility for a GitHub account, one of its repositories, or both in the same request.
    /// The account (and, optionally, repository) are identified by name. Account-level and repository-level
    /// changes are independent and may both be supplied in the same request. At least one of `enabled` or
    /// `repository.enabled` must be provided. If the account name matches installations on more than one host,
    /// `host` must be supplied to disambiguate, otherwise a 409 is returned. Returns a 404 if the CI Visibility
    /// GitHub integration is not enabled for this organization, or if the given account or repository cannot be
    /// found by name.
    pub async fn update_ci_app_git_hub_account(
        &self,
        body: crate::datadogV2::model::CIAppGitHubAccountUpdateRequest,
    ) -> Result<
        crate::datadogV2::model::CIAppGitHubAccountResponse,
        datadog::Error<UpdateCIAppGitHubAccountError>,
    > {
        match self
            .update_ci_app_git_hub_account_with_http_info(body)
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

    /// Enable or disable CI Visibility for a GitHub account, one of its repositories, or both in the same request.
    /// The account (and, optionally, repository) are identified by name. Account-level and repository-level
    /// changes are independent and may both be supplied in the same request. At least one of `enabled` or
    /// `repository.enabled` must be provided. If the account name matches installations on more than one host,
    /// `host` must be supplied to disambiguate, otherwise a 409 is returned. Returns a 404 if the CI Visibility
    /// GitHub integration is not enabled for this organization, or if the given account or repository cannot be
    /// found by name.
    pub async fn update_ci_app_git_hub_account_with_http_info(
        &self,
        body: crate::datadogV2::model::CIAppGitHubAccountUpdateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::CIAppGitHubAccountResponse>,
        datadog::Error<UpdateCIAppGitHubAccountError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.update_ci_app_git_hub_account";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/ci/github/accounts",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::PATCH, local_uri_str.as_str());

        // build headers
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", HeaderValue::from_static("application/json"));
        headers.insert("Accept", HeaderValue::from_static("application/json"));

        // build user agent
        match HeaderValue::from_str(
            local_configuration
                .package_user_agent(
                    "ci-visibility",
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
            match serde_json::from_str::<crate::datadogV2::model::CIAppGitHubAccountResponse>(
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
            let local_entity: Option<UpdateCIAppGitHubAccountError> =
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
