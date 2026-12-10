// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// How a hosted endpoint was configured during the run.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkEndpointConfigAttributes {
    /// When the configuration was read. Defaults to when it is declared.
    #[serde(rename = "captured_at")]
    pub captured_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Inference engine of the deployment.
    #[serde(rename = "engine")]
    pub engine: Option<crate::datadogV2::model::GpuBenchmarkInferenceEngine>,
    /// Version of the engine.
    #[serde(rename = "engine_version")]
    pub engine_version: Option<String>,
    /// Groups of workers, by role, each role at most once.
    #[serde(rename = "groups")]
    pub groups: Vec<crate::datadogV2::model::GpuBenchmarkEndpointConfigGroup>,
    /// Model served.
    #[serde(rename = "model")]
    pub model: Option<String>,
    /// Where the declared configuration came from: written by hand (`declared`), or read from the Baseten API (`baseten_api`).
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::GpuBenchmarkEndpointConfigSource,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkEndpointConfigAttributes {
    pub fn new(
        groups: Vec<crate::datadogV2::model::GpuBenchmarkEndpointConfigGroup>,
        source: crate::datadogV2::model::GpuBenchmarkEndpointConfigSource,
    ) -> GpuBenchmarkEndpointConfigAttributes {
        GpuBenchmarkEndpointConfigAttributes {
            captured_at: None,
            engine: None,
            engine_version: None,
            groups,
            model: None,
            source,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn captured_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.captured_at = Some(value);
        self
    }

    pub fn engine(mut self, value: crate::datadogV2::model::GpuBenchmarkInferenceEngine) -> Self {
        self.engine = Some(value);
        self
    }

    pub fn engine_version(mut self, value: String) -> Self {
        self.engine_version = Some(value);
        self
    }

    pub fn model(mut self, value: String) -> Self {
        self.model = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkEndpointConfigAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkEndpointConfigAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkEndpointConfigAttributesVisitor {
            type Value = GpuBenchmarkEndpointConfigAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut captured_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut engine: Option<crate::datadogV2::model::GpuBenchmarkInferenceEngine> = None;
                let mut engine_version: Option<String> = None;
                let mut groups: Option<
                    Vec<crate::datadogV2::model::GpuBenchmarkEndpointConfigGroup>,
                > = None;
                let mut model: Option<String> = None;
                let mut source: Option<crate::datadogV2::model::GpuBenchmarkEndpointConfigSource> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "captured_at" => {
                            if v.is_null() {
                                continue;
                            }
                            captured_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "engine" => {
                            if v.is_null() {
                                continue;
                            }
                            engine = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _engine) = engine {
                                match _engine {
                                    crate::datadogV2::model::GpuBenchmarkInferenceEngine::UnparsedObject(_engine) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "engine_version" => {
                            if v.is_null() {
                                continue;
                            }
                            engine_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "groups" => {
                            groups = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model" => {
                            if v.is_null() {
                                continue;
                            }
                            model = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::GpuBenchmarkEndpointConfigSource::UnparsedObject(_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let groups = groups.ok_or_else(|| M::Error::missing_field("groups"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;

                let content = GpuBenchmarkEndpointConfigAttributes {
                    captured_at,
                    engine,
                    engine_version,
                    groups,
                    model,
                    source,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkEndpointConfigAttributesVisitor)
    }
}
