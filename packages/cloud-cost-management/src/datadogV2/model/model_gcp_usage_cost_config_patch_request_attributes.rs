// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for Google Cloud Usage Cost config patch request. Send `is_enabled` alone to change the account status, or `is_enabled: true` with `cud_metadata_config` to update the committed use discount (CUD) metadata export. A CUD metadata update never changes the account status.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GCPUsageCostConfigPatchRequestAttributes {
    /// The BigQuery table that holds the Google Cloud committed use discount (CUD) metadata export. Send `project_id`, `dataset_id`, and `table_id` to set the export, or an empty object to turn it off.
    #[serde(rename = "cud_metadata_config")]
    pub cud_metadata_config: Option<crate::datadogV2::model::GCPCudMetadataConfigPatch>,
    /// Whether or not the Cloud Cost Management account is enabled. Must be `true` when `cud_metadata_config` is sent. In that case, the account status doesn't change.
    #[serde(rename = "is_enabled")]
    pub is_enabled: bool,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl GCPUsageCostConfigPatchRequestAttributes {
    pub fn new(is_enabled: bool) -> GCPUsageCostConfigPatchRequestAttributes {
        GCPUsageCostConfigPatchRequestAttributes {
            cud_metadata_config: None,
            is_enabled,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn cud_metadata_config(
        mut self,
        value: crate::datadogV2::model::GCPCudMetadataConfigPatch,
    ) -> Self {
        self.cud_metadata_config = Some(value);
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

impl<'de> Deserialize<'de> for GCPUsageCostConfigPatchRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct GCPUsageCostConfigPatchRequestAttributesVisitor;
        impl<'a> Visitor<'a> for GCPUsageCostConfigPatchRequestAttributesVisitor {
            type Value = GCPUsageCostConfigPatchRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cud_metadata_config: Option<
                    crate::datadogV2::model::GCPCudMetadataConfigPatch,
                > = None;
                let mut is_enabled: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cud_metadata_config" => {
                            if v.is_null() {
                                continue;
                            }
                            cud_metadata_config =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_enabled" => {
                            is_enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let is_enabled = is_enabled.ok_or_else(|| M::Error::missing_field("is_enabled"))?;

                let content = GCPUsageCostConfigPatchRequestAttributes {
                    cud_metadata_config,
                    is_enabled,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(GCPUsageCostConfigPatchRequestAttributesVisitor)
    }
}
