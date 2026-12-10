// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Where a dataset is in its cluster: a file (Mooncake traces) or a directory of
/// per-trace JSON files (Weka traces) on a PersistentVolumeClaim of the cluster's
/// benchmark namespace, `datadog-gpu-benchmark`. Runs mount it read-only; Datadog never
/// reads it, so its records are only checked when a run loads them. Required for a
/// dataset in a cluster, and not allowed otherwise.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkDatasetVolume {
    /// The name of the PersistentVolumeClaim, a DNS-1123 subdomain. The `datadog-gpu-benchmark` Helm chart creates `datadog-gpu-benchmark-datasets` with `datasetVolume.enabled`.
    #[serde(rename = "claim_name")]
    pub claim_name: String,
    /// The path of the dataset, relative to the volume's root, already clean and without `..` segments.
    #[serde(rename = "path")]
    pub path: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkDatasetVolume {
    pub fn new(claim_name: String, path: String) -> GpuBenchmarkDatasetVolume {
        GpuBenchmarkDatasetVolume {
            claim_name,
            path,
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

impl<'de> Deserialize<'de> for GpuBenchmarkDatasetVolume {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkDatasetVolumeVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkDatasetVolumeVisitor {
            type Value = GpuBenchmarkDatasetVolume;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut claim_name: Option<String> = None;
                let mut path: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "claim_name" => {
                            claim_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "path" => {
                            path = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let claim_name = claim_name.ok_or_else(|| M::Error::missing_field("claim_name"))?;
                let path = path.ok_or_else(|| M::Error::missing_field("path"))?;

                let content = GpuBenchmarkDatasetVolume {
                    claim_name,
                    path,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkDatasetVolumeVisitor)
    }
}
