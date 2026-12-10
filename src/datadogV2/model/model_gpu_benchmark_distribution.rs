// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A normal distribution of a count, such as tokens or turns.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDistribution {
    /// Mean of the distribution.
    #[serde(rename = "mean")]
    pub mean: i64,
    /// Standard deviation of the distribution.
    #[serde(rename = "stddev")]
    pub stddev: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkDistribution {
    pub fn new(mean: i64) -> GpuBenchmarkDistribution {
        GpuBenchmarkDistribution {
            mean,
            stddev: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn stddev(mut self, value: i64) -> Self {
        self.stddev = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkDistribution {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDistributionVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDistributionVisitor {
            type Value = GpuBenchmarkDistribution;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut mean: Option<i64> = None;
                let mut stddev: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "mean" => {
                            mean = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "stddev" => {
                            if v.is_null() {
                                continue;
                            }
                            stddev = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let mean = mean.ok_or_else(|| M::Error::missing_field("mean"))?;

                let content = GpuBenchmarkDistribution {
                    mean,
                    stddev,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkDistributionVisitor)
    }
}
