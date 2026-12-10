// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Sets the benchmark's schedule, as the caller. On update, it replaces the schedule as a
/// whole, and `{}` removes it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkScheduleInput {
    /// A 5-field cron expression, evaluated in UTC, that fires at most once an hour. Empty
    /// removes the schedule.
    #[serde(rename = "cron")]
    pub cron: Option<String>,
    /// Keeps the cron without starting runs.
    #[serde(rename = "paused")]
    pub paused: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkScheduleInput {
    pub fn new() -> GpuBenchmarkScheduleInput {
        GpuBenchmarkScheduleInput {
            cron: None,
            paused: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn cron(mut self, value: String) -> Self {
        self.cron = Some(value);
        self
    }

    pub fn paused(mut self, value: bool) -> Self {
        self.paused = Some(value);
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

impl Default for GpuBenchmarkScheduleInput {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkScheduleInput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkScheduleInputVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkScheduleInputVisitor {
            type Value = GpuBenchmarkScheduleInput;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cron: Option<String> = None;
                let mut paused: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cron" => {
                            if v.is_null() {
                                continue;
                            }
                            cron = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "paused" => {
                            if v.is_null() {
                                continue;
                            }
                            paused = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = GpuBenchmarkScheduleInput {
                    cron,
                    paused,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkScheduleInputVisitor)
    }
}
