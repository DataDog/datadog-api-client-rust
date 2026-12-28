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

/// ListSpansGetOptionalParams is a struct for passing parameters to the method [`SpansAPI::list_spans_get`]
#[non_exhaustive]
#[derive(Clone, Default, Debug)]
pub struct ListSpansGetOptionalParams {
    /// The search query, following the
    /// [span search syntax](<https://docs.datadoghq.com/tracing/trace_explorer/query_syntax/>).
    /// Reserved fields (`service`, `env`, `version`, `resource_name`, `operation_name`, `status`, `span_id`,
    /// `trace_id`, `type`) take no `@` prefix, and neither do tags such as `host` or primary tags such as
    /// `datacenter`. Span attributes need one, for example `@span.kind:server` or `@http.status_code:500`.
    /// Wrap values that contain special characters such as `:`, `{`, `}`, `(`, `)`, or spaces in double quotes,
    /// for example `@http.route:"/api/v1/users/{id}"` or `resource_name:"GET /api/v1/users"`.
    /// Wildcards do not work inside quotes, so to combine a wildcard with special characters, escape each one
    /// with `\` instead, for example `resource_name:Clients\:\:*`.
    pub filter_query: Option<String>,
    /// Minimum timestamp for requested spans. Supports date-time ISO8601, date math, and regular timestamps (milliseconds).
    /// Pass a string, such as `"now-15m"` or an ISO8601 timestamp. In JavaScript, use
    /// `startDate.toISOString()` to convert the start `Date` to a string before passing it.
    pub filter_from: Option<String>,
    /// Maximum timestamp for requested spans. Supports date-time ISO8601, date math, and regular timestamps (milliseconds).
    /// Pass a string, such as `"now"` or an ISO8601 timestamp. In JavaScript, use
    /// `endDate.toISOString()` to convert the end `Date` to a string before passing it.
    pub filter_to: Option<String>,
    /// Sort by `timestamp` for oldest first or `-timestamp` for newest first.
    pub sort: Option<crate::datadogV2::model::SpansSort>,
    /// List following results with a cursor provided in the previous query.
    pub page_cursor: Option<String>,
    /// Maximum number of spans in the response. Use an integer, such as `25`, not a quoted number or a fractional value.
    pub page_limit: Option<i32>,
    /// Span fields to return, for example `error.message`, `http.*`, or `kube_cluster_name`. Each entry matches custom attribute
    /// paths and tag keys, with or without a leading `@`, and `*` matches any run of characters.
    /// Selecting a parent such as `error` or `http` returns its whole object.
    /// The `custom`, `tags`, and `error` fields are filtered; top-level span fields such as IDs, `service`,
    /// `resource_name`, `status`, and timestamps are always returned.
    /// When omitted, all fields are returned. At most 100 entries of up to 256 characters each.
    /// Values may be passed as repeated query parameters or as a single comma-separated value.
    pub include_fields: Option<Vec<String>>,
}

impl ListSpansGetOptionalParams {
    /// The search query, following the
    /// [span search syntax](<https://docs.datadoghq.com/tracing/trace_explorer/query_syntax/>).
    /// Reserved fields (`service`, `env`, `version`, `resource_name`, `operation_name`, `status`, `span_id`,
    /// `trace_id`, `type`) take no `@` prefix, and neither do tags such as `host` or primary tags such as
    /// `datacenter`. Span attributes need one, for example `@span.kind:server` or `@http.status_code:500`.
    /// Wrap values that contain special characters such as `:`, `{`, `}`, `(`, `)`, or spaces in double quotes,
    /// for example `@http.route:"/api/v1/users/{id}"` or `resource_name:"GET /api/v1/users"`.
    /// Wildcards do not work inside quotes, so to combine a wildcard with special characters, escape each one
    /// with `\` instead, for example `resource_name:Clients\:\:*`.
    pub fn filter_query(mut self, value: String) -> Self {
        self.filter_query = Some(value);
        self
    }
    /// Minimum timestamp for requested spans. Supports date-time ISO8601, date math, and regular timestamps (milliseconds).
    /// Pass a string, such as `"now-15m"` or an ISO8601 timestamp. In JavaScript, use
    /// `startDate.toISOString()` to convert the start `Date` to a string before passing it.
    pub fn filter_from(mut self, value: String) -> Self {
        self.filter_from = Some(value);
        self
    }
    /// Maximum timestamp for requested spans. Supports date-time ISO8601, date math, and regular timestamps (milliseconds).
    /// Pass a string, such as `"now"` or an ISO8601 timestamp. In JavaScript, use
    /// `endDate.toISOString()` to convert the end `Date` to a string before passing it.
    pub fn filter_to(mut self, value: String) -> Self {
        self.filter_to = Some(value);
        self
    }
    /// Sort by `timestamp` for oldest first or `-timestamp` for newest first.
    pub fn sort(mut self, value: crate::datadogV2::model::SpansSort) -> Self {
        self.sort = Some(value);
        self
    }
    /// List following results with a cursor provided in the previous query.
    pub fn page_cursor(mut self, value: String) -> Self {
        self.page_cursor = Some(value);
        self
    }
    /// Maximum number of spans in the response. Use an integer, such as `25`, not a quoted number or a fractional value.
    pub fn page_limit(mut self, value: i32) -> Self {
        self.page_limit = Some(value);
        self
    }
    /// Span fields to return, for example `error.message`, `http.*`, or `kube_cluster_name`. Each entry matches custom attribute
    /// paths and tag keys, with or without a leading `@`, and `*` matches any run of characters.
    /// Selecting a parent such as `error` or `http` returns its whole object.
    /// The `custom`, `tags`, and `error` fields are filtered; top-level span fields such as IDs, `service`,
    /// `resource_name`, `status`, and timestamps are always returned.
    /// When omitted, all fields are returned. At most 100 entries of up to 256 characters each.
    /// Values may be passed as repeated query parameters or as a single comma-separated value.
    pub fn include_fields(mut self, value: Vec<String>) -> Self {
        self.include_fields = Some(value);
        self
    }
}

/// AggregateSpansError is a struct for typed errors of method [`SpansAPI::aggregate_spans`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AggregateSpansError {
    APIErrorResponse(crate::datadogV2::model::APIErrorResponse),
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSpansError is a struct for typed errors of method [`SpansAPI::list_spans`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSpansError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// ListSpansGetError is a struct for typed errors of method [`SpansAPI::list_spans_get`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ListSpansGetError {
    JSONAPIErrorResponse(crate::datadogV2::model::JSONAPIErrorResponse),
    UnknownValue(serde_json::Value),
}

/// Search and aggregate your spans from your Datadog platform over HTTP.
#[derive(Debug, Clone)]
pub struct SpansAPI {
    config: datadog::Configuration,
    client: reqwest_middleware::ClientWithMiddleware,
}

impl Default for SpansAPI {
    fn default() -> Self {
        Self::with_config(datadog::Configuration::default())
    }
}

impl SpansAPI {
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

    /// The API endpoint to aggregate spans into buckets and compute metrics and timeseries.
    /// This endpoint is rate limited to `300` requests per minute per organization.
    ///
    /// A request can generate at most 10,000 groups across all `group_by` entries, or 400,000 groups
    /// including time buckets when a `timeseries` compute is used. Set `limit` on each `group_by` entry
    /// to stay within these bounds. Requests over long time ranges or with many groups are more resource-intensive
    /// and can fail. To reduce load, narrow the time range or lower the `limit` on each `group_by` entry.
    pub async fn aggregate_spans(
        &self,
        body: crate::datadogV2::model::SpansAggregateRequest,
    ) -> Result<crate::datadogV2::model::SpansAggregateResponse, datadog::Error<AggregateSpansError>>
    {
        match self.aggregate_spans_with_http_info(body).await {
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

    /// The API endpoint to aggregate spans into buckets and compute metrics and timeseries.
    /// This endpoint is rate limited to `300` requests per minute per organization.
    ///
    /// A request can generate at most 10,000 groups across all `group_by` entries, or 400,000 groups
    /// including time buckets when a `timeseries` compute is used. Set `limit` on each `group_by` entry
    /// to stay within these bounds. Requests over long time ranges or with many groups are more resource-intensive
    /// and can fail. To reduce load, narrow the time range or lower the `limit` on each `group_by` entry.
    pub async fn aggregate_spans_with_http_info(
        &self,
        body: crate::datadogV2::model::SpansAggregateRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SpansAggregateResponse>,
        datadog::Error<AggregateSpansError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.aggregate_spans";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/spans/analytics/aggregate",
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
            match serde_json::from_str::<crate::datadogV2::model::SpansAggregateResponse>(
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
            let local_entity: Option<AggregateSpansError> =
                serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List endpoint returns spans that match a span search query.
    /// [Results are paginated][1].
    ///
    /// Use this endpoint to build complex spans filtering and search.
    /// Set `sort` to `timestamp` (oldest first) or `-timestamp` (newest first).
    /// Omit `page.cursor` for the first page. For subsequent pages, pass the response
    /// `meta.page.after` as `page.cursor` with the same filters and sort, until no cursor is returned.
    /// This endpoint is rate limited to `300` requests per minute per organization.
    ///
    /// [1]: /logs/guide/collect-multiple-logs-with-pagination?tab=v2api
    pub async fn list_spans(
        &self,
        body: crate::datadogV2::model::SpansListRequest,
    ) -> Result<crate::datadogV2::model::SpansListResponse, datadog::Error<ListSpansError>> {
        match self.list_spans_with_http_info(body).await {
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

    pub fn list_spans_with_pagination(
        &self,
        mut body: crate::datadogV2::model::SpansListRequest,
    ) -> impl Stream<Item = Result<crate::datadogV2::model::Span, datadog::Error<ListSpansError>>> + '_
    {
        try_stream! {
            let mut page_size: i32 = 10;
            if body.data.is_none() {
                body.data = Some(crate::datadogV2::model::SpansListRequestData::new());
            }
            if body.data.as_ref().unwrap().attributes.is_none() {
                body.data.as_mut().unwrap().attributes = Some(crate::datadogV2::model::SpansListRequestAttributes::new());
            }
            if body.data.as_ref().unwrap().attributes.as_ref().unwrap().page.is_none() {
                body.data.as_mut().unwrap().attributes.as_mut().unwrap().page = Some(crate::datadogV2::model::SpansListRequestPage::new());
            }
            if body.data.as_ref().unwrap().attributes.as_ref().unwrap().page.as_ref().unwrap().limit.is_none() {
                body.data.as_mut().unwrap().attributes.as_mut().unwrap().page.as_mut().unwrap().limit = Some(page_size);
            } else {
                page_size = body.data.as_ref().unwrap().attributes.as_ref().unwrap().page.as_ref().unwrap().limit.unwrap().clone();
            }
            loop {
                let resp = self.list_spans( body.clone(),).await?;
                let Some(data) = resp.data else { break };

                let r = data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(meta) = resp.meta else { break };
                let Some(page) = meta.page else { break };
                let Some(after) = page.after else { break };

                body.data.as_mut().unwrap().attributes.as_mut().unwrap().page.as_mut().unwrap().cursor = Some(after);
            }
        }
    }

    /// List endpoint returns spans that match a span search query.
    /// [Results are paginated][1].
    ///
    /// Use this endpoint to build complex spans filtering and search.
    /// Set `sort` to `timestamp` (oldest first) or `-timestamp` (newest first).
    /// Omit `page.cursor` for the first page. For subsequent pages, pass the response
    /// `meta.page.after` as `page.cursor` with the same filters and sort, until no cursor is returned.
    /// This endpoint is rate limited to `300` requests per minute per organization.
    ///
    /// [1]: /logs/guide/collect-multiple-logs-with-pagination?tab=v2api
    pub async fn list_spans_with_http_info(
        &self,
        body: crate::datadogV2::model::SpansListRequest,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SpansListResponse>,
        datadog::Error<ListSpansError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_spans";

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/spans/events/search",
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
            match serde_json::from_str::<crate::datadogV2::model::SpansListResponse>(&local_content)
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
            let local_entity: Option<ListSpansError> = serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }

    /// List endpoint returns spans that match a span search query.
    /// [Results are paginated][1].
    ///
    /// Use this endpoint to see your latest spans.
    /// Omit `page[cursor]` for the first page. For subsequent pages, pass the response
    /// `meta.page.after` as `page[cursor]` with the same filters and sort, until no cursor is returned.
    /// This endpoint is rate limited to `300` requests per minute per organization.
    ///
    /// [1]: /logs/guide/collect-multiple-logs-with-pagination?tab=v2api
    pub async fn list_spans_get(
        &self,
        params: ListSpansGetOptionalParams,
    ) -> Result<crate::datadogV2::model::SpansListResponse, datadog::Error<ListSpansGetError>> {
        match self.list_spans_get_with_http_info(params).await {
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

    pub fn list_spans_get_with_pagination(
        &self,
        mut params: ListSpansGetOptionalParams,
    ) -> impl Stream<Item = Result<crate::datadogV2::model::Span, datadog::Error<ListSpansGetError>>> + '_
    {
        try_stream! {
            let mut page_size: i32 = 10;
            if params.page_limit.is_none() {
                params.page_limit = Some(page_size);
            } else {
                page_size = params.page_limit.unwrap().clone();
            }
            loop {
                let resp = self.list_spans_get(params.clone()).await?;
                let Some(data) = resp.data else { break };

                let r = data;
                let count = r.len();
                for team in r {
                    yield team;
                }
                if count == 0 {
                    break;
                }
                let Some(meta) = resp.meta else { break };
                let Some(page) = meta.page else { break };
                let Some(after) = page.after else { break };

                params.page_cursor = Some(after);
            }
        }
    }

    /// List endpoint returns spans that match a span search query.
    /// [Results are paginated][1].
    ///
    /// Use this endpoint to see your latest spans.
    /// Omit `page[cursor]` for the first page. For subsequent pages, pass the response
    /// `meta.page.after` as `page[cursor]` with the same filters and sort, until no cursor is returned.
    /// This endpoint is rate limited to `300` requests per minute per organization.
    ///
    /// [1]: /logs/guide/collect-multiple-logs-with-pagination?tab=v2api
    pub async fn list_spans_get_with_http_info(
        &self,
        params: ListSpansGetOptionalParams,
    ) -> Result<
        datadog::ResponseContent<crate::datadogV2::model::SpansListResponse>,
        datadog::Error<ListSpansGetError>,
    > {
        let local_configuration = &self.config;
        let local_operation_id = "v2.list_spans_get";

        // unbox and build optional parameters
        let filter_query = params.filter_query;
        let filter_from = params.filter_from;
        let filter_to = params.filter_to;
        let sort = params.sort;
        let page_cursor = params.page_cursor;
        let page_limit = params.page_limit;
        let include_fields = params.include_fields;

        let local_client = &self.client;

        let local_uri_str = format!(
            "{}/api/v2/spans/events",
            local_configuration.get_operation_host(local_operation_id)
        );
        let mut local_req_builder =
            local_client.request(reqwest::Method::GET, local_uri_str.as_str());

        if let Some(ref local_query_param) = filter_query {
            local_req_builder =
                local_req_builder.query(&[("filter[query]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_from {
            local_req_builder =
                local_req_builder.query(&[("filter[from]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = filter_to {
            local_req_builder =
                local_req_builder.query(&[("filter[to]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = sort {
            local_req_builder =
                local_req_builder.query(&[("sort", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_cursor {
            local_req_builder =
                local_req_builder.query(&[("page[cursor]", &local_query_param.to_string())]);
        };
        if let Some(ref local_query_param) = page_limit {
            local_req_builder =
                local_req_builder.query(&[("page[limit]", &local_query_param.to_string())]);
        };
        if let Some(ref local) = include_fields {
            for param in local {
                local_req_builder =
                    local_req_builder.query(&[("include_fields", &param.to_string())]);
            }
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
            match serde_json::from_str::<crate::datadogV2::model::SpansListResponse>(&local_content)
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
            let local_entity: Option<ListSpansGetError> = serde_json::from_str(&local_content).ok();
            let local_error = datadog::ResponseContent {
                status: local_status,
                content: local_content,
                entity: local_entity,
            };
            Err(datadog::Error::ResponseError(local_error))
        }
    }
}
