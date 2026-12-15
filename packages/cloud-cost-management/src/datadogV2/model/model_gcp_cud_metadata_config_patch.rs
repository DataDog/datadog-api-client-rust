// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The BigQuery table that holds the Google Cloud committed use discount (CUD) metadata export. Send `project_id`, `dataset_id`, and `table_id` to set the export, or an empty object to turn it off.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GCPCudMetadataConfigPatch {
    /// The BigQuery dataset ID of the CUD metadata export.
    #[serde(rename = "dataset_id")]
    pub dataset_id: Option<String>,
    /// The Google Cloud project ID of the CUD metadata export.
    #[serde(rename = "project_id")]
    pub project_id: Option<String>,
    /// The BigQuery table ID of the CUD metadata export. Google names this table, so it is always `cud_subscriptions_export`.
    #[serde(rename = "table_id")]
    pub table_id: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GCPCudMetadataConfigPatch {
    pub fn new() -> GCPCudMetadataConfigPatch {
        GCPCudMetadataConfigPatch {
            dataset_id: None,
            project_id: None,
            table_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn dataset_id(mut self, value: String) -> Self {
        self.dataset_id = Some(value);
        self
    }

    pub fn project_id(mut self, value: String) -> Self {
        self.project_id = Some(value);
        self
    }

    pub fn table_id(mut self, value: String) -> Self {
        self.table_id = Some(value);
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

impl Default for GCPCudMetadataConfigPatch {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for GCPCudMetadataConfigPatch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GCPCudMetadataConfigPatchVisitor;
        impl<'a> Visitor<'a> for GCPCudMetadataConfigPatchVisitor {
            type Value = GCPCudMetadataConfigPatch;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut dataset_id: Option<String> = None;
                let mut project_id: Option<String> = None;
                let mut table_id: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "dataset_id" => {
                            if v.is_null() {
                                continue;
                            }
                            dataset_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "project_id" => {
                            if v.is_null() {
                                continue;
                            }
                            project_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "table_id" => {
                            if v.is_null() {
                                continue;
                            }
                            table_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = GCPCudMetadataConfigPatch {
                    dataset_id,
                    project_id,
                    table_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GCPCudMetadataConfigPatchVisitor)
    }
}
