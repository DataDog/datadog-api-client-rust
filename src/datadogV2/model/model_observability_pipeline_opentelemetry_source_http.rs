// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Settings for the HTTP listener of the `opentelemetry` source. Only supported in logs pipelines;
/// does not apply to OTLP over gRPC. Requires Observability Pipelines Worker 2.27.0 or later.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineOpentelemetrySourceHttp {
    /// Exact HTTP request header names whose values are copied onto each log event, as top-level fields
    /// named after the header. Names are matched case-insensitively. A field that already exists on the
    /// event is kept, and a header missing from the request sets its field to `null`.
    ///
    /// Header values become event data: they are sent to downstream destinations and appear in Live
    /// Capture samples. Credential headers, such as `Authorization` and the source's own token headers,
    /// are rejected.
    #[serde(rename = "headers")]
    pub headers: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineOpentelemetrySourceHttp {
    pub fn new() -> ObservabilityPipelineOpentelemetrySourceHttp {
        ObservabilityPipelineOpentelemetrySourceHttp {
            headers: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn headers(mut self, value: Vec<String>) -> Self {
        self.headers = Some(value);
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

impl Default for ObservabilityPipelineOpentelemetrySourceHttp {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ObservabilityPipelineOpentelemetrySourceHttp {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineOpentelemetrySourceHttpVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineOpentelemetrySourceHttpVisitor {
            type Value = ObservabilityPipelineOpentelemetrySourceHttp;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut headers: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "headers" => {
                            if v.is_null() {
                                continue;
                            }
                            headers = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ObservabilityPipelineOpentelemetrySourceHttp {
                    headers,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineOpentelemetrySourceHttpVisitor)
    }
}
