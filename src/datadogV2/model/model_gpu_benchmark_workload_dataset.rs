// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A dataset of the organization, replayed instead of synthetic prompts: `input_tokens`,
/// `output_tokens`, `turns` and `dataset_entries` keep their values but are ignored. Not
/// allowed with a scenario. The dataset must be ready, and where the benchmark runs: an
/// uploaded dataset for runs from Datadog, a dataset in the same cluster for runs in a
/// cluster.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuBenchmarkWorkloadDataset {
    /// The ID of the dataset.
    #[serde(rename = "dataset_id")]
    pub dataset_id: uuid::Uuid,
    /// The name of the dataset when the run started. Only returned on runs.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// How a dataset is replayed: `concurrency` has `concurrency` users replay its sessions, honoring their recorded delays; `timestamps` sends each request at its recorded time, with `concurrency` as a cap and no warm-up, and needs a dataset whose records all have a timestamp.
    #[serde(rename = "replay")]
    pub replay: Option<crate::datadogV2::model::GpuBenchmarkDatasetReplay>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GpuBenchmarkWorkloadDataset {
    pub fn new(dataset_id: uuid::Uuid) -> GpuBenchmarkWorkloadDataset {
        GpuBenchmarkWorkloadDataset {
            dataset_id,
            name: None,
            replay: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn replay(mut self, value: crate::datadogV2::model::GpuBenchmarkDatasetReplay) -> Self {
        self.replay = Some(value);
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

impl<'de> Deserialize<'de> for GpuBenchmarkWorkloadDataset {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GpuBenchmarkWorkloadDatasetVisitor;
        impl<'a> Visitor<'a> for GpuBenchmarkWorkloadDatasetVisitor {
            type Value = GpuBenchmarkWorkloadDataset;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut dataset_id: Option<uuid::Uuid> = None;
                let mut name: Option<String> = None;
                let mut replay: Option<crate::datadogV2::model::GpuBenchmarkDatasetReplay> = None;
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
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "replay" => {
                            if v.is_null() {
                                continue;
                            }
                            replay = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _replay) = replay {
                                match _replay {
                                    crate::datadogV2::model::GpuBenchmarkDatasetReplay::UnparsedObject(_replay) => {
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
                let dataset_id = dataset_id.ok_or_else(|| M::Error::missing_field("dataset_id"))?;

                let content = GpuBenchmarkWorkloadDataset {
                    dataset_id,
                    name,
                    replay,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GpuBenchmarkWorkloadDatasetVisitor)
    }
}
