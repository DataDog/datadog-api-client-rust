// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an uploaded benchmark dataset part.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDatasetPartAttributes {
    /// The ID of the dataset the part belongs to.
    #[serde(rename = "dataset_id")]
    pub dataset_id: String,
    /// The encoding of an uploaded part, `gzip` when the part was sent gzipped, `identity` otherwise.
    #[serde(rename = "encoding")]
    pub encoding: crate::datadogV2::model::GpuBenchmarkDatasetPartEncoding,
    /// Whether the records of the part have timestamps.
    #[serde(rename = "has_timestamps")]
    pub has_timestamps: bool,
    /// The part number.
    #[serde(rename = "part")]
    pub part: i64,
    /// The number of records of the part.
    #[serde(rename = "record_count")]
    pub record_count: i64,
    /// The size of the part in bytes.
    #[serde(rename = "size_bytes")]
    pub size_bytes: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkDatasetPartAttributes {
    pub fn new(
        dataset_id: String,
        encoding: crate::datadogV2::model::GpuBenchmarkDatasetPartEncoding,
        has_timestamps: bool,
        part: i64,
        record_count: i64,
        size_bytes: i64,
    ) -> GpuBenchmarkDatasetPartAttributes {
        GpuBenchmarkDatasetPartAttributes {
            dataset_id,
            encoding,
            has_timestamps,
            part,
            record_count,
            size_bytes,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for GpuBenchmarkDatasetPartAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDatasetPartAttributesVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDatasetPartAttributesVisitor {
            type Value = GpuBenchmarkDatasetPartAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut dataset_id: Option<String> = None;
                let mut encoding: Option<crate::datadogV2::model::GpuBenchmarkDatasetPartEncoding> =
                    None;
                let mut has_timestamps: Option<bool> = None;
                let mut part: Option<i64> = None;
                let mut record_count: Option<i64> = None;
                let mut size_bytes: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "dataset_id" => {
                            dataset_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "encoding" => {
                            encoding = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _encoding) = encoding {
                                match _encoding {
                                    crate::datadogV2::model::GpuBenchmarkDatasetPartEncoding::UnparsedObject(_encoding) => {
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
                        "part" => {
                            part = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "record_count" => {
                            record_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "size_bytes" => {
                            size_bytes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let dataset_id = dataset_id.ok_or_else(|| M::Error::missing_field("dataset_id"))?;
                let encoding = encoding.ok_or_else(|| M::Error::missing_field("encoding"))?;
                let has_timestamps =
                    has_timestamps.ok_or_else(|| M::Error::missing_field("has_timestamps"))?;
                let part = part.ok_or_else(|| M::Error::missing_field("part"))?;
                let record_count =
                    record_count.ok_or_else(|| M::Error::missing_field("record_count"))?;
                let size_bytes = size_bytes.ok_or_else(|| M::Error::missing_field("size_bytes"))?;

                let content = GpuBenchmarkDatasetPartAttributes {
                    dataset_id,
                    encoding,
                    has_timestamps,
                    part,
                    record_count,
                    size_bytes,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkDatasetPartAttributesVisitor)
    }
}
