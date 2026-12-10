// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a benchmark dataset. Its content is never returned.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDatasetAttributes {
    /// When the upload of the dataset completed. Set once the dataset is ready.
    #[serde(rename = "completed_at")]
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When the dataset was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// The UUID of the user who created the dataset.
    #[serde(rename = "created_by")]
    pub created_by: String,
    /// The format of the records of a benchmark dataset.
    #[serde(rename = "format")]
    pub format: crate::datadogV2::model::GpuBenchmarkDatasetFormat,
    /// Whether the records of the dataset have timestamps, which `timestamps` replay needs. Computed from the records of an uploaded dataset; declared for a dataset in a cluster, and always true for Weka traces.
    #[serde(rename = "has_timestamps")]
    pub has_timestamps: bool,
    /// Where runs execute. Part of the run definition.
    #[serde(rename = "location")]
    pub location: Option<crate::datadogV2::model::GpuBenchmarkLocation>,
    /// The name of the dataset.
    #[serde(rename = "name")]
    pub name: String,
    /// The number of parts of the dataset. Set once an uploaded dataset is ready. Not set for a dataset in a cluster.
    #[serde(rename = "part_count")]
    pub part_count: Option<i64>,
    /// The number of records of the dataset. Set once an uploaded dataset is ready. 0 for a dataset in a cluster, which Datadog never reads.
    #[serde(rename = "record_count")]
    pub record_count: i64,
    /// The size of the dataset in bytes. Set once an uploaded dataset is ready. 0 for a dataset in a cluster, which Datadog never reads.
    #[serde(rename = "size_bytes")]
    pub size_bytes: i64,
    /// The status of a benchmark dataset, `uploading` until its upload completes, then `ready`. A dataset in a cluster has nothing to upload, and is `ready` once created.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::GpuBenchmarkDatasetStatus,
    /// When the dataset was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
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

impl GpuBenchmarkDatasetAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: String,
        format: crate::datadogV2::model::GpuBenchmarkDatasetFormat,
        has_timestamps: bool,
        name: String,
        record_count: i64,
        size_bytes: i64,
        status: crate::datadogV2::model::GpuBenchmarkDatasetStatus,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> GpuBenchmarkDatasetAttributes {
        GpuBenchmarkDatasetAttributes {
            completed_at: None,
            created_at,
            created_by,
            format,
            has_timestamps,
            location: None,
            name,
            part_count: None,
            record_count,
            size_bytes,
            status,
            updated_at,
            volume: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn completed_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.completed_at = Some(value);
        self
    }

    pub fn location(mut self, value: crate::datadogV2::model::GpuBenchmarkLocation) -> Self {
        self.location = Some(value);
        self
    }

    pub fn part_count(mut self, value: i64) -> Self {
        self.part_count = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkDatasetAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDatasetAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDatasetAttributesVisitor {
            type Value = GpuBenchmarkDatasetAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut completed_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<String> = None;
                let mut format: Option<crate::datadogV2::model::GpuBenchmarkDatasetFormat> = None;
                let mut has_timestamps: Option<bool> = None;
                let mut location: Option<crate::datadogV2::model::GpuBenchmarkLocation> = None;
                let mut name: Option<String> = None;
                let mut part_count: Option<i64> = None;
                let mut record_count: Option<i64> = None;
                let mut size_bytes: Option<i64> = None;
                let mut status: Option<crate::datadogV2::model::GpuBenchmarkDatasetStatus> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut volume: Option<crate::datadogV2::model::GpuBenchmarkDatasetVolume> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "completed_at" => {
                            if v.is_null() {
                                continue;
                            }
                            completed_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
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
                        "part_count" => {
                            if v.is_null() {
                                continue;
                            }
                            part_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "record_count" => {
                            record_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "size_bytes" => {
                            size_bytes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::GpuBenchmarkDatasetStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_by = created_by.ok_or_else(|| M::Error::missing_field("created_by"))?;
                let format = format.ok_or_else(|| M::Error::missing_field("format"))?;
                let has_timestamps =
                    has_timestamps.ok_or_else(|| M::Error::missing_field("has_timestamps"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let record_count =
                    record_count.ok_or_else(|| M::Error::missing_field("record_count"))?;
                let size_bytes = size_bytes.ok_or_else(|| M::Error::missing_field("size_bytes"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;

                let content = GpuBenchmarkDatasetAttributes {
                    completed_at,
                    created_at,
                    created_by,
                    format,
                    has_timestamps,
                    location,
                    name,
                    part_count,
                    record_count,
                    size_bytes,
                    status,
                    updated_at,
                    volume,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkDatasetAttributesVisitor)
    }
}
