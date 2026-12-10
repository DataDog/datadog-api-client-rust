// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes to create a benchmark dataset with.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDatasetCreateAttributes {
    /// The format of the records of a benchmark dataset.
    #[serde(rename = "format")]
    pub format: crate::datadogV2::model::GpuBenchmarkDatasetFormat,
    /// For a `mooncake_trace` dataset in a cluster, declares that every record has a timestamp, for `timestamps` replay. Weka traces always have them. Not allowed for an uploaded dataset, whose value is computed from its records.
    #[serde(rename = "has_timestamps")]
    pub has_timestamps: Option<bool>,
    /// Where runs execute. Part of the run definition.
    #[serde(rename = "location")]
    pub location: Option<crate::datadogV2::model::GpuBenchmarkLocation>,
    /// The name of the dataset, from 1 to 200 characters.
    #[serde(rename = "name")]
    pub name: String,
    /// Where a dataset is in its cluster: a file (Mooncake traces) or a directory of
    /// per-trace JSON files (Weka traces) on a PersistentVolumeClaim of the cluster's
    /// benchmark namespace, `datadog-gpu-benchmark`. Runs mount it read-only; Datadog never
    /// reads it, so its records are only checked when a run loads them. Required for a
    /// dataset in a cluster, and not allowed otherwise.
    #[serde(rename = "volume")]
    pub volume: Option<crate::datadogV2::model::GpuBenchmarkDatasetVolume>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkDatasetCreateAttributes {
    pub fn new(
        format: crate::datadogV2::model::GpuBenchmarkDatasetFormat,
        name: String,
    ) -> GpuBenchmarkDatasetCreateAttributes {
        GpuBenchmarkDatasetCreateAttributes {
            format,
            has_timestamps: None,
            location: None,
            name,
            volume: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn has_timestamps(mut self, value: bool) -> Self {
        self.has_timestamps = Some(value);
        self
    }

    pub fn location(mut self, value: crate::datadogV2::model::GpuBenchmarkLocation) -> Self {
        self.location = Some(value);
        self
    }

    pub fn volume(mut self, value: crate::datadogV2::model::GpuBenchmarkDatasetVolume) -> Self {
        self.volume = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkDatasetCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDatasetCreateAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDatasetCreateAttributesVisitor {
            type Value = GpuBenchmarkDatasetCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut format: Option<crate::datadogV2::model::GpuBenchmarkDatasetFormat> = None;
                let mut has_timestamps: Option<bool> = None;
                let mut location: Option<crate::datadogV2::model::GpuBenchmarkLocation> = None;
                let mut name: Option<String> = None;
                let mut volume: Option<crate::datadogV2::model::GpuBenchmarkDatasetVolume> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "format" => {
                            format = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _format) = format {
                                match _format {
                                    crate::datadogV2::model::GpuBenchmarkDatasetFormat::UnparsedObject(_format) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "has_timestamps" => {
                            if v.is_null() {
                                continue;
                            }
                            has_timestamps =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "location" => {
                            if v.is_null() {
                                continue;
                            }
                            location = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "volume" => {
                            if v.is_null() {
                                continue;
                            }
                            volume = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let format = format.ok_or_else(|| M::Error::missing_field("format"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = GpuBenchmarkDatasetCreateAttributes {
                    format,
                    has_timestamps,
                    location,
                    name,
                    volume,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkDatasetCreateAttributesVisitor)
    }
}
