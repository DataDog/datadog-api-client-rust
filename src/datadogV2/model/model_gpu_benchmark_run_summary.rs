// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Results of a run, once recorded: latencies in milliseconds, throughput per second.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkRunSummary {
    /// Share of requests within the targets, from 0 to 1. Only set when the run has targets.
    #[serde(rename = "good_request_fraction")]
    pub good_request_fraction: Option<f64>,
    /// Percentiles, mean and standard deviation of a latency over the successful requests, in milliseconds.
    #[serde(rename = "itl_ms")]
    pub itl_ms: crate::datadogV2::model::GpuBenchmarkLatencyStats,
    /// Output tokens per second, across all requests.
    #[serde(rename = "output_token_throughput")]
    pub output_token_throughput: f64,
    /// Requests completed per second.
    #[serde(rename = "request_throughput")]
    pub request_throughput: f64,
    /// The sessions replayed during the run's profiling phase, end to end. Only for runs that
    /// replay traces, with a scenario or a dataset. A session is a root session and the
    /// subagents it spawned, such as one agentic investigation. Only the completed sessions,
    /// those the end of a fixed-duration phase didn't cut, count in the durations and the
    /// rate.
    #[serde(rename = "sessions")]
    pub sessions: Option<crate::datadogV2::model::GpuBenchmarkSessionSummary>,
    /// Number of requests that succeeded, the samples behind the latency means and standard deviations.
    #[serde(rename = "successful_request_count")]
    pub successful_request_count: Option<i64>,
    /// Input and output tokens per second, across all requests.
    #[serde(rename = "total_token_throughput")]
    pub total_token_throughput: f64,
    /// Percentiles, mean and standard deviation of a latency over the successful requests, in milliseconds.
    #[serde(rename = "ttft_ms")]
    pub ttft_ms: crate::datadogV2::model::GpuBenchmarkLatencyStats,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkRunSummary {
    pub fn new(
        itl_ms: crate::datadogV2::model::GpuBenchmarkLatencyStats,
        output_token_throughput: f64,
        request_throughput: f64,
        total_token_throughput: f64,
        ttft_ms: crate::datadogV2::model::GpuBenchmarkLatencyStats,
    ) -> GpuBenchmarkRunSummary {
        GpuBenchmarkRunSummary {
            good_request_fraction: None,
            itl_ms,
            output_token_throughput,
            request_throughput,
            sessions: None,
            successful_request_count: None,
            total_token_throughput,
            ttft_ms,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn good_request_fraction(mut self, value: f64) -> Self {
        self.good_request_fraction = Some(value);
        self
    }

    pub fn sessions(mut self, value: crate::datadogV2::model::GpuBenchmarkSessionSummary) -> Self {
        self.sessions = Some(value);
        self
    }

    pub fn successful_request_count(mut self, value: i64) -> Self {
        self.successful_request_count = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkRunSummary {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkRunSummaryVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkRunSummaryVisitor {
            type Value = GpuBenchmarkRunSummary;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut good_request_fraction: Option<f64> = None;
                let mut itl_ms: Option<crate::datadogV2::model::GpuBenchmarkLatencyStats> = None;
                let mut output_token_throughput: Option<f64> = None;
                let mut request_throughput: Option<f64> = None;
                let mut sessions: Option<crate::datadogV2::model::GpuBenchmarkSessionSummary> =
                    None;
                let mut successful_request_count: Option<i64> = None;
                let mut total_token_throughput: Option<f64> = None;
                let mut ttft_ms: Option<crate::datadogV2::model::GpuBenchmarkLatencyStats> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "good_request_fraction" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            good_request_fraction =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "itl_ms" => {
                            itl_ms = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "output_token_throughput" => {
                            output_token_throughput =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "request_throughput" => {
                            request_throughput =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sessions" => {
                            if v.is_null() {
                                continue;
                            }
                            sessions = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "successful_request_count" => {
                            if v.is_null() {
                                continue;
                            }
                            successful_request_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total_token_throughput" => {
                            total_token_throughput =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let itl_ms = itl_ms.ok_or_else(|| M::Error::missing_field("itl_ms"))?;
                let output_token_throughput = output_token_throughput
                    .ok_or_else(|| M::Error::missing_field("output_token_throughput"))?;
                let request_throughput = request_throughput
                    .ok_or_else(|| M::Error::missing_field("request_throughput"))?;
                let total_token_throughput = total_token_throughput
                    .ok_or_else(|| M::Error::missing_field("total_token_throughput"))?;
                let ttft_ms = ttft_ms.ok_or_else(|| M::Error::missing_field("ttft_ms"))?;

                let content = GpuBenchmarkRunSummary {
                    good_request_fraction,
                    itl_ms,
                    output_token_throughput,
                    request_throughput,
                    sessions,
                    successful_request_count,
                    total_token_throughput,
                    ttft_ms,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkRunSummaryVisitor)
    }
}
