// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Archive Search settings for this Google Cloud Storage destination.
/// The object and its fields are optional and accept null.
/// The API matches field names case-insensitively and can return the names as submitted.
/// Use the documented spelling with generated clients.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch {
    /// The Google Cloud service account email for Archive Search.
    #[serde(
        rename = "client_email",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub client_email: Option<Option<String>>,
    /// Whether Archive Search is enabled for this destination.
    #[serde(
        rename = "enabled",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub enabled: Option<Option<bool>>,
    /// The Google Cloud project ID for Archive Search.
    #[serde(
        rename = "project_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub project_id: Option<Option<String>>,
    /// The Datadog archive record ID for this destination.
    #[serde(
        rename = "reconciledArchiveRecordId",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub reconciled_archive_record_id: Option<Option<String>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch {
    pub fn new() -> ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch {
        ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch {
            client_email: None,
            enabled: None,
            project_id: None,
            reconciled_archive_record_id: None,
            _unparsed: false,
        }
    }

    pub fn client_email(mut self, value: Option<String>) -> Self {
        self.client_email = Some(value);
        self
    }

    pub fn enabled(mut self, value: Option<bool>) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn project_id(mut self, value: Option<String>) -> Self {
        self.project_id = Some(value);
        self
    }

    pub fn reconciled_archive_record_id(mut self, value: Option<String>) -> Self {
        self.reconciled_archive_record_id = Some(value);
        self
    }
}

impl Default for ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearchVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearchVisitor {
            type Value = ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut client_email: Option<Option<String>> = None;
                let mut enabled: Option<Option<bool>> = None;
                let mut project_id: Option<Option<String>> = None;
                let mut reconciled_archive_record_id: Option<Option<String>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "client_email" => {
                            client_email =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "project_id" => {
                            project_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reconciledArchiveRecordId" => {
                            reconciled_archive_record_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearch {
                    client_email,
                    enabled,
                    project_id,
                    reconciled_archive_record_id,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(ObservabilityPipelineGoogleCloudStorageDestinationArchiveSearchVisitor)
    }
}
