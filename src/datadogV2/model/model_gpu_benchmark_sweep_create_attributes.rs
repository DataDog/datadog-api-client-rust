// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a sweep to start. A search takes a range, a curve its levels.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkSweepCreateAttributes {
    /// Concurrency levels, ascending and without repeats.
    #[serde(rename = "concurrency_levels")]
    pub concurrency_levels: Option<Vec<i64>>,
    /// Share of requests within the targets a step needs to pass: greater than 0 and at most 1.
    #[serde(rename = "goodput_threshold")]
    pub goodput_threshold: Option<f64>,
    /// Kind of sweep. `search` finds the highest concurrency whose share of requests within the targets reaches `goodput_threshold`, and needs targets; `curve` runs every concurrency in `concurrency_levels`.
    #[serde(rename = "kind")]
    pub kind: crate::datadogV2::model::GpuBenchmarkSweepKind,
    /// Highest concurrency of a search, at least `min_concurrency`.
    #[serde(rename = "max_concurrency")]
    pub max_concurrency: Option<i64>,
    /// Lowest concurrency of a search.
    #[serde(rename = "min_concurrency")]
    pub min_concurrency: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkSweepCreateAttributes {
    pub fn new(
        kind: crate::datadogV2::model::GpuBenchmarkSweepKind,
    ) -> GpuBenchmarkSweepCreateAttributes {
        GpuBenchmarkSweepCreateAttributes {
            concurrency_levels: None,
            goodput_threshold: None,
            kind,
            max_concurrency: None,
            min_concurrency: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn concurrency_levels(mut self, value: Vec<i64>) -> Self {
        self.concurrency_levels = Some(value);
        self
    }

    pub fn goodput_threshold(mut self, value: f64) -> Self {
        self.goodput_threshold = Some(value);
        self
    }

    pub fn max_concurrency(mut self, value: i64) -> Self {
        self.max_concurrency = Some(value);
        self
    }

    pub fn min_concurrency(mut self, value: i64) -> Self {
        self.min_concurrency = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkSweepCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkSweepCreateAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkSweepCreateAttributesVisitor {
            type Value = GpuBenchmarkSweepCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut concurrency_levels: Option<Vec<i64>> = None;
                let mut goodput_threshold: Option<f64> = None;
                let mut kind: Option<crate::datadogV2::model::GpuBenchmarkSweepKind> = None;
                let mut max_concurrency: Option<i64> = None;
                let mut min_concurrency: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "concurrency_levels" => {
                            if v.is_null() {
                                continue;
                            }
                            concurrency_levels =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "goodput_threshold" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            goodput_threshold =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _kind) = kind {
                                match _kind {
                                    crate::datadogV2::model::GpuBenchmarkSweepKind::UnparsedObject(_kind) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "max_concurrency" => {
                            if v.is_null() {
                                continue;
                            }
                            max_concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min_concurrency" => {
                            if v.is_null() {
                                continue;
                            }
                            min_concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;

                let content = GpuBenchmarkSweepCreateAttributes {
                    concurrency_levels,
                    goodput_threshold,
                    kind,
                    max_concurrency,
                    min_concurrency,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkSweepCreateAttributesVisitor)
    }
}
