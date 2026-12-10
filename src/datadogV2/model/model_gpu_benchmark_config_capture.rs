// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The deployment's configuration at one phase of the run.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkConfigCapture {
    /// When the configuration was read.
    #[serde(rename = "captured_at")]
    pub captured_at: chrono::DateTime<chrono::Utc>,
    /// Inference engine of the deployment.
    #[serde(rename = "engine")]
    pub engine: crate::datadogV2::model::GpuBenchmarkInferenceEngine,
    /// Version of the engine.
    #[serde(rename = "engine_version")]
    pub engine_version: Option<String>,
    /// Groups of workers, by role.
    #[serde(rename = "groups")]
    pub groups: Vec<crate::datadogV2::model::GpuBenchmarkConfigGroup>,
    /// Model served.
    #[serde(rename = "model")]
    pub model: Option<String>,
    /// Whether every source of the configuration was read: `complete`, `partial` (a source could not be read) or `failed` (none could).
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::GpuBenchmarkConfigCaptureStatus,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkConfigCapture {
    pub fn new(
        captured_at: chrono::DateTime<chrono::Utc>,
        engine: crate::datadogV2::model::GpuBenchmarkInferenceEngine,
        groups: Vec<crate::datadogV2::model::GpuBenchmarkConfigGroup>,
        status: crate::datadogV2::model::GpuBenchmarkConfigCaptureStatus,
    ) -> GpuBenchmarkConfigCapture {
        GpuBenchmarkConfigCapture {
            captured_at,
            engine,
            engine_version: None,
            groups,
            model: None,
            status,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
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

impl<'de> Deserialize<'de> for GpuBenchmarkConfigCapture {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkConfigCaptureVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkConfigCaptureVisitor {
            type Value = GpuBenchmarkConfigCapture;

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
                let mut groups: Option<Vec<crate::datadogV2::model::GpuBenchmarkConfigGroup>> =
                    None;
                let mut model: Option<String> = None;
                let mut status: Option<crate::datadogV2::model::GpuBenchmarkConfigCaptureStatus> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "captured_at" => {
                            captured_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "engine" => {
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
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::GpuBenchmarkConfigCaptureStatus::UnparsedObject(_status) => {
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
                let captured_at =
                    captured_at.ok_or_else(|| M::Error::missing_field("captured_at"))?;
                let engine = engine.ok_or_else(|| M::Error::missing_field("engine"))?;
                let groups = groups.ok_or_else(|| M::Error::missing_field("groups"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = GpuBenchmarkConfigCapture {
                    captured_at,
                    engine,
                    engine_version,
                    groups,
                    model,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkConfigCaptureVisitor)
    }
}
