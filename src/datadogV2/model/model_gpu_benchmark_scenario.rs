// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A named AIPerf scenario, which fixes everything but the load.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkScenario {
    /// Context length of the replayed traces. Use `256k` for endpoints with a context window of about 256k tokens.
    #[serde(rename = "context")]
    pub context: Option<crate::datadogV2::model::GpuBenchmarkScenarioContext>,
    /// Length of the profiling phase, in seconds.
    #[serde(rename = "duration_seconds")]
    pub duration_seconds: Option<i64>,
    /// A named AIPerf scenario. `agentx` replays the AgentX traces published by SemiAnalysis: coding agent sessions, with their timing.
    #[serde(rename = "name")]
    pub name: crate::datadogV2::model::GpuBenchmarkScenarioName,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkScenario {
    pub fn new(name: crate::datadogV2::model::GpuBenchmarkScenarioName) -> GpuBenchmarkScenario {
        GpuBenchmarkScenario {
            context: None,
            duration_seconds: None,
            name,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn context(mut self, value: crate::datadogV2::model::GpuBenchmarkScenarioContext) -> Self {
        self.context = Some(value);
        self
    }

    pub fn duration_seconds(mut self, value: i64) -> Self {
        self.duration_seconds = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkScenario {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkScenarioVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkScenarioVisitor {
            type Value = GpuBenchmarkScenario;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut context: Option<crate::datadogV2::model::GpuBenchmarkScenarioContext> =
                    None;
                let mut duration_seconds: Option<i64> = None;
                let mut name: Option<crate::datadogV2::model::GpuBenchmarkScenarioName> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "context" => {
                            if v.is_null() {
                                continue;
                            }
                            context = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _context) = context {
                                match _context {
                                    crate::datadogV2::model::GpuBenchmarkScenarioContext::UnparsedObject(_context) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "duration_seconds" => {
                            if v.is_null() {
                                continue;
                            }
                            duration_seconds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _name) = name {
                                match _name {
                                    crate::datadogV2::model::GpuBenchmarkScenarioName::UnparsedObject(_name) => {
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
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = GpuBenchmarkScenario {
                    context,
                    duration_seconds,
                    name,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkScenarioVisitor)
    }
}
