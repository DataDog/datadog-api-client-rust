// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Archive Search settings for this Amazon S3 destination.
/// The object and its fields are optional and accept null.
/// The API matches field names case-insensitively and can return the names as submitted.
/// Use the documented spelling with generated clients.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineAmazonS3DestinationArchiveSearch {
    /// The AWS access key ID for Archive Search.
    #[serde(
        rename = "access_key_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub access_key_id: Option<Option<String>>,
    /// The AWS account ID for Archive Search.
    #[serde(
        rename = "account_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub account_id: Option<Option<String>>,
    /// Whether Archive Search is enabled for this destination.
    #[serde(
        rename = "enabled",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub enabled: Option<Option<bool>>,
    /// The Datadog archive record ID for this destination.
    #[serde(
        rename = "reconciledArchiveRecordId",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub reconciled_archive_record_id: Option<Option<String>>,
    /// The AWS IAM role name for Archive Search.
    #[serde(
        rename = "role_name",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub role_name: Option<Option<String>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineAmazonS3DestinationArchiveSearch {
    pub fn new() -> ObservabilityPipelineAmazonS3DestinationArchiveSearch {
        ObservabilityPipelineAmazonS3DestinationArchiveSearch {
            access_key_id: None,
            account_id: None,
            enabled: None,
            reconciled_archive_record_id: None,
            role_name: None,
            _unparsed: false,
        }
    }

    pub fn access_key_id(mut self, value: Option<String>) -> Self {
        self.access_key_id = Some(value);
        self
    }

    pub fn account_id(mut self, value: Option<String>) -> Self {
        self.account_id = Some(value);
        self
    }

    pub fn enabled(mut self, value: Option<bool>) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn reconciled_archive_record_id(mut self, value: Option<String>) -> Self {
        self.reconciled_archive_record_id = Some(value);
        self
    }

    pub fn role_name(mut self, value: Option<String>) -> Self {
        self.role_name = Some(value);
        self
    }
}

impl Default for ObservabilityPipelineAmazonS3DestinationArchiveSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ObservabilityPipelineAmazonS3DestinationArchiveSearch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineAmazonS3DestinationArchiveSearchVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineAmazonS3DestinationArchiveSearchVisitor {
            type Value = ObservabilityPipelineAmazonS3DestinationArchiveSearch;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut access_key_id: Option<Option<String>> = None;
                let mut account_id: Option<Option<String>> = None;
                let mut enabled: Option<Option<bool>> = None;
                let mut reconciled_archive_record_id: Option<Option<String>> = None;
                let mut role_name: Option<Option<String>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "access_key_id" => {
                            access_key_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "account_id" => {
                            account_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reconciledArchiveRecordId" => {
                            reconciled_archive_record_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "role_name" => {
                            role_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = ObservabilityPipelineAmazonS3DestinationArchiveSearch {
                    access_key_id,
                    account_id,
                    enabled,
                    reconciled_archive_record_id,
                    role_name,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineAmazonS3DestinationArchiveSearchVisitor)
    }
}
