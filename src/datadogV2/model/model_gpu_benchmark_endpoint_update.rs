// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Changes to the endpoint. Omitted fields are left unchanged; `extra_body: {}` removes the extra body and `server_metrics_urls: []` removes the server metrics URLs.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkEndpointUpdate {
    /// Fields merged into the body of every request, such as sampling parameters. At most 32
    /// fields and 4096 bytes encoded. Fields that runs set themselves are rejected: `model`,
    /// `messages`, `prompt`, `stream`, `stream_options`, `n`, `max_tokens`,
    /// `max_completion_tokens`, `min_tokens` (see `workload.force_min_tokens`) and
    /// `ignore_eos`. Part of the run definition. Stored and returned as is, so not for
    /// secrets: use headers. On update, it replaces the stored extra body as a whole, and `{}`
    /// removes it.
    #[serde(rename = "extra_body")]
    pub extra_body: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Custom headers to send with every request.
    #[serde(rename = "headers")]
    pub headers: Option<Vec<crate::datadogV2::model::GpuBenchmarkHeaderInput>>,
    /// Model name sent in requests.
    #[serde(rename = "model")]
    pub model: Option<String>,
    /// Prometheus endpoints scraped during runs in addition to the endpoint's own, such as an
    /// engine worker's `/metrics` behind a frontend. Each follows the same host rules as
    /// `endpoint.url` for the benchmark's location, and appears once. Not part of the run
    /// definition. On update, they replace the stored URLs as a whole, and `[]` removes them.
    #[serde(rename = "server_metrics_urls")]
    pub server_metrics_urls: Option<Vec<String>>,
    /// Whether requests stream their responses.
    #[serde(rename = "streaming")]
    pub streaming: Option<bool>,
    /// Base URL of the endpoint.
    #[serde(rename = "url")]
    pub url: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkEndpointUpdate {
    pub fn new() -> GpuBenchmarkEndpointUpdate {
        GpuBenchmarkEndpointUpdate {
            extra_body: None,
            headers: None,
            model: None,
            server_metrics_urls: None,
            streaming: None,
            url: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn extra_body(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.extra_body = Some(value);
        self
    }

    pub fn headers(mut self, value: Vec<crate::datadogV2::model::GpuBenchmarkHeaderInput>) -> Self {
        self.headers = Some(value);
        self
    }

    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
        self
    }

    pub fn server_metrics_urls(mut self, value: Vec<String>) -> Self {
        self.server_metrics_urls = Some(value);
        self
    }

    pub fn streaming(mut self, value: bool) -> Self {
        self.streaming = Some(value);
        self
    }

    pub fn url(mut self, value: String) -> Self {
        self.url = Some(value);
        self
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl Default for GpuBenchmarkEndpointUpdate {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkEndpointUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkEndpointUpdateVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkEndpointUpdateVisitor {
            type Value = GpuBenchmarkEndpointUpdate;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut extra_body: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut headers: Option<Vec<crate::datadogV2::model::GpuBenchmarkHeaderInput>> =
                    None;
                let mut model: Option<String> = None;
                let mut server_metrics_urls: Option<Vec<String>> = None;
                let mut streaming: Option<bool> = None;
                let mut url: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "extra_body" => {
                            if v.is_null() {
                                continue;
                            }
                            extra_body = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "headers" => {
                            if v.is_null() {
                                continue;
                            }
                            headers = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model" => {
                            if v.is_null() {
                                continue;
                            }
                            model = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "server_metrics_urls" => {
                            if v.is_null() {
                                continue;
                            }
                            server_metrics_urls =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "streaming" => {
                            if v.is_null() {
                                continue;
                            }
                            streaming = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "url" => {
                            if v.is_null() {
                                continue;
                            }
                            url = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = GpuBenchmarkEndpointUpdate {
                    extra_body,
                    headers,
                    model,
                    server_metrics_urls,
                    streaming,
                    url,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkEndpointUpdateVisitor)
    }
}
