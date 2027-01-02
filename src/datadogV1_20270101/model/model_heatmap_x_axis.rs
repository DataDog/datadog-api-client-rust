// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Heatmap XAxis.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeatmapXAxis {
    /// Number of time buckets to target,
    /// This is currently only applicable for distribution of points.
    /// (Group distributions use the rollup modifier)
    #[serde(rename = "num_buckets")]
    pub num_buckets: Option<f64>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl HeatmapXAxis {
    pub fn new() -> HeatmapXAxis {
        HeatmapXAxis {
            num_buckets: None,
            _unparsed: false,
        }
    }

    pub fn num_buckets(mut self, value: f64) -> Self {
        self.num_buckets = Some(value);
        self
    }
}

impl Default for HeatmapXAxis {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for HeatmapXAxis {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HeatmapXAxisVisitor;
        impl<'a> Visitor<'a> for HeatmapXAxisVisitor {
            type Value = HeatmapXAxis;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut num_buckets: Option<f64> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "num_buckets" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            num_buckets =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = HeatmapXAxis {
                    num_buckets,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(HeatmapXAxisVisitor)
    }
}
