// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The multipart body of a run import.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkRunImportRequest {
    /// The run's AIPerf summary file, `profile_export_aiperf.json`, from AIPerf 0.13 or later. Required.
    #[serde(rename = "file")]
    pub file: Option<Vec<u8>>,
    /// The UTC offset of the file's `start_time` and `end_time` when they have none, from `-12:00` to
    /// `+14:00`. Times with an offset keep it. Defaults to UTC.
    #[serde(rename = "utc_offset")]
    pub utc_offset: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkRunImportRequest {
    pub fn new() -> GpuBenchmarkRunImportRequest {
        GpuBenchmarkRunImportRequest {
            file: None,
            utc_offset: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn file(mut self, value: Vec<u8>) -> Self {
        self.file = Some(value);
        self
    }

    pub fn utc_offset(mut self, value: String) -> Self {
        self.utc_offset = Some(value);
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

impl Default for GpuBenchmarkRunImportRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkRunImportRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkRunImportRequestVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkRunImportRequestVisitor {
            type Value = GpuBenchmarkRunImportRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut file: Option<Vec<u8>> = None;
                let mut utc_offset: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "file" => {
                            if v.is_null() {
                                continue;
                            }
                            file = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "utc_offset" => {
                            if v.is_null() {
                                continue;
                            }
                            utc_offset = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = GpuBenchmarkRunImportRequest {
                    file,
                    utc_offset,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkRunImportRequestVisitor)
    }
}
