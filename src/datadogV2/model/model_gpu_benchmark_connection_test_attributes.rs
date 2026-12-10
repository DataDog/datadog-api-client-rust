// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// What one test request to the endpoint got back.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkConnectionTestAttributes {
    /// The OpenAI-compatible chat completions endpoint under test.
    #[serde(rename = "endpoint")]
    pub endpoint: crate::datadogV2::model::GpuBenchmarkEndpoint,
    /// Why the request failed.
    #[serde(rename = "error")]
    pub error: Option<String>,
    /// Status code of the chat completion response. Omitted when there was none.
    #[serde(rename = "http_status")]
    pub http_status: Option<i64>,
    /// Time to the whole response, in milliseconds.
    #[serde(rename = "latency_ms")]
    pub latency_ms: f64,
    /// Whether `GET /v1/models` lists the model. Omitted when the endpoint doesn't serve it.
    #[serde(rename = "model_listed")]
    pub model_listed: Option<bool>,
    /// Whether the endpoint answered with a success status and at least one token.
    #[serde(rename = "ok")]
    pub ok: bool,
    /// Number of output tokens received.
    #[serde(rename = "output_tokens")]
    pub output_tokens: i64,
    /// Whether the content arrived in more than one chunk.
    #[serde(rename = "streamed")]
    pub streamed: bool,
    /// Time to the first content token, or to the whole response when not streaming, in milliseconds.
    #[serde(rename = "ttft_ms")]
    pub ttft_ms: f64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkConnectionTestAttributes {
    pub fn new(
        endpoint: crate::datadogV2::model::GpuBenchmarkEndpoint,
        latency_ms: f64,
        ok: bool,
        output_tokens: i64,
        streamed: bool,
        ttft_ms: f64,
    ) -> GpuBenchmarkConnectionTestAttributes {
        GpuBenchmarkConnectionTestAttributes {
            endpoint,
            error: None,
            http_status: None,
            latency_ms,
            model_listed: None,
            ok,
            output_tokens,
            streamed,
            ttft_ms,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn error(mut self, value: String) -> Self {
        self.error = Some(value);
        self
    }

    pub fn http_status(mut self, value: i64) -> Self {
        self.http_status = Some(value);
        self
    }

    pub fn model_listed(mut self, value: bool) -> Self {
        self.model_listed = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkConnectionTestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkConnectionTestAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkConnectionTestAttributesVisitor {
            type Value = GpuBenchmarkConnectionTestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut endpoint: Option<crate::datadogV2::model::GpuBenchmarkEndpoint> = None;
                let mut error: Option<String> = None;
                let mut http_status: Option<i64> = None;
                let mut latency_ms: Option<f64> = None;
                let mut model_listed: Option<bool> = None;
                let mut ok: Option<bool> = None;
                let mut output_tokens: Option<i64> = None;
                let mut streamed: Option<bool> = None;
                let mut ttft_ms: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "endpoint" => {
                            endpoint = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "error" => {
                            if v.is_null() {
                                continue;
                            }
                            error = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "http_status" => {
                            if v.is_null() {
                                continue;
                            }
                            http_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "latency_ms" => {
                            latency_ms = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model_listed" => {
                            if v.is_null() {
                                continue;
                            }
                            model_listed =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ok" => {
                            ok = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "output_tokens" => {
                            output_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "streamed" => {
                            streamed = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ttft_ms" => {
                            ttft_ms = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let endpoint = endpoint.ok_or_else(|| M::Error::missing_field("endpoint"))?;
                let latency_ms = latency_ms.ok_or_else(|| M::Error::missing_field("latency_ms"))?;
                let ok = ok.ok_or_else(|| M::Error::missing_field("ok"))?;
                let output_tokens =
                    output_tokens.ok_or_else(|| M::Error::missing_field("output_tokens"))?;
                let streamed = streamed.ok_or_else(|| M::Error::missing_field("streamed"))?;
                let ttft_ms = ttft_ms.ok_or_else(|| M::Error::missing_field("ttft_ms"))?;

                let content = GpuBenchmarkConnectionTestAttributes {
                    endpoint,
                    error,
                    http_status,
                    latency_ms,
                    model_listed,
                    ok,
                    output_tokens,
                    streamed,
                    ttft_ms,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkConnectionTestAttributesVisitor)
    }
}
