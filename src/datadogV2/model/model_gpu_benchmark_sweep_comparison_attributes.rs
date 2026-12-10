// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A sweep compared step by step, matching steps by concurrency.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkSweepComparisonAttributes {
    /// One comparison per completed step that has a run to compare with.
    #[serde(rename = "steps")]
    pub steps: Vec<crate::datadogV2::model::GpuBenchmarkSweepComparisonStep>,
    /// The sweep compared with, when one was requested.
    #[serde(rename = "with_sweep_id")]
    pub with_sweep_id: Option<uuid::Uuid>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkSweepComparisonAttributes {
    pub fn new(
        steps: Vec<crate::datadogV2::model::GpuBenchmarkSweepComparisonStep>,
    ) -> GpuBenchmarkSweepComparisonAttributes {
        GpuBenchmarkSweepComparisonAttributes {
            steps,
            with_sweep_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn with_sweep_id(mut self, value: uuid::Uuid) -> Self {
        self.with_sweep_id = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkSweepComparisonAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkSweepComparisonAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkSweepComparisonAttributesVisitor {
            type Value = GpuBenchmarkSweepComparisonAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut steps: Option<
                    Vec<crate::datadogV2::model::GpuBenchmarkSweepComparisonStep>,
                > = None;
                let mut with_sweep_id: Option<uuid::Uuid> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "steps" => {
                            steps = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "with_sweep_id" => {
                            if v.is_null() {
                                continue;
                            }
                            with_sweep_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let steps = steps.ok_or_else(|| M::Error::missing_field("steps"))?;

                let content = GpuBenchmarkSweepComparisonAttributes {
                    steps,
                    with_sweep_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkSweepComparisonAttributesVisitor)
    }
}
