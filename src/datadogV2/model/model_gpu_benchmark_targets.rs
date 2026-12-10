// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Latency targets. A request within all of them counts as a good request. Zero or omitted means no target.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkTargets {
    /// Target inter-token latency (time per output token), in milliseconds.
    #[serde(rename = "itl_ms")]
    pub itl_ms: Option<f64>,
    /// Target time to first token, in milliseconds.
    #[serde(rename = "ttft_ms")]
    pub ttft_ms: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkTargets {
    pub fn new() -> GpuBenchmarkTargets {
        GpuBenchmarkTargets {
            itl_ms: None,
            ttft_ms: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn itl_ms(mut self, value: f64) -> Self {
        self.itl_ms = Some(value);
        self
    }

    pub fn ttft_ms(mut self, value: f64) -> Self {
        self.ttft_ms = Some(value);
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

impl Default for GpuBenchmarkTargets {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkTargets {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkTargetsVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkTargetsVisitor {
            type Value = GpuBenchmarkTargets;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut itl_ms: Option<f64> = None;
                let mut ttft_ms: Option<f64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "itl_ms" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            itl_ms = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ttft_ms" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            ttft_ms = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = GpuBenchmarkTargets {
                    itl_ms,
                    ttft_ms,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkTargetsVisitor)
    }
}
