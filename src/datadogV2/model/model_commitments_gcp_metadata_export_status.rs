// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Health of the committed use discount metadata export of a GCP billing account.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CommitmentsGcpMetadataExportStatus {
    /// The GCP billing account ID.
    #[serde(rename = "billing_account_id")]
    pub billing_account_id: String,
    /// Error codes reported for the metadata export. Omitted when there are none.
    #[serde(rename = "error_codes")]
    pub error_codes: Option<Vec<i32>>,
    /// State of the committed use discount metadata export of a GCP billing account.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::CommitmentsGcpMetadataExportState,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CommitmentsGcpMetadataExportStatus {
    pub fn new(
        billing_account_id: String,
        status: crate::datadogV2::model::CommitmentsGcpMetadataExportState,
    ) -> CommitmentsGcpMetadataExportStatus {
        CommitmentsGcpMetadataExportStatus {
            billing_account_id,
            error_codes: None,
            status,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn error_codes(mut self, value: Vec<i32>) -> Self {
        self.error_codes = Some(value);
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

impl<'de> Deserialize<'de> for CommitmentsGcpMetadataExportStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CommitmentsGcpMetadataExportStatusVisitor;
        impl<'a> Visitor<'a> for CommitmentsGcpMetadataExportStatusVisitor {
            type Value = CommitmentsGcpMetadataExportStatus;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut billing_account_id: Option<String> = None;
                let mut error_codes: Option<Vec<i32>> = None;
                let mut status: Option<crate::datadogV2::model::CommitmentsGcpMetadataExportState> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "billing_account_id" => {
                            billing_account_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "error_codes" => {
                            if v.is_null() {
                                continue;
                            }
                            error_codes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::CommitmentsGcpMetadataExportState::UnparsedObject(_status) => {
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
                let billing_account_id = billing_account_id
                    .ok_or_else(|| M::Error::missing_field("billing_account_id"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = CommitmentsGcpMetadataExportStatus {
                    billing_account_id,
                    error_codes,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CommitmentsGcpMetadataExportStatusVisitor)
    }
}
