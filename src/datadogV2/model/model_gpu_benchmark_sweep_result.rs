// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The highest concurrency within the targets.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkSweepResult {
    /// The highest concurrency within the targets. Omitted when the kind is `none`.
    #[serde(rename = "concurrency")]
    pub concurrency: Option<i64>,
    /// Outcome of a sweep: `found` (a level above the result failed), `reached_max` (the highest level tried passed, so the result is a lower bound) or `none` (even the lowest level failed).
    #[serde(rename = "kind")]
    pub kind: crate::datadogV2::model::GpuBenchmarkSweepResultKind,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkSweepResult {
    pub fn new(
        kind: crate::datadogV2::model::GpuBenchmarkSweepResultKind,
    ) -> GpuBenchmarkSweepResult {
        GpuBenchmarkSweepResult {
            concurrency: None,
            kind,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn concurrency(mut self, value: i64) -> Self {
        self.concurrency = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkSweepResult {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkSweepResultVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkSweepResultVisitor {
            type Value = GpuBenchmarkSweepResult;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut concurrency: Option<i64> = None;
                let mut kind: Option<crate::datadogV2::model::GpuBenchmarkSweepResultKind> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "concurrency" => {
                            if v.is_null() {
                                continue;
                            }
                            concurrency =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _kind) = kind {
                                match _kind {
                                    crate::datadogV2::model::GpuBenchmarkSweepResultKind::UnparsedObject(_kind) => {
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
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;

                let content = GpuBenchmarkSweepResult {
                    concurrency,
                    kind,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkSweepResultVisitor)
    }
}
