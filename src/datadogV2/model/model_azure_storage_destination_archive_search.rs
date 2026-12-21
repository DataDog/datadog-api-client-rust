// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Archive Search settings for this Azure Blob Storage destination.
/// The object and its fields are optional and accept null.
/// The API matches field names case-insensitively and can return the names as submitted.
/// Use the documented spelling with generated clients.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AzureStorageDestinationArchiveSearch {
    /// The Microsoft Entra application client ID for Archive Search.
    #[serde(
        rename = "client_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub client_id: Option<Option<String>>,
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
    /// The Azure storage account name for Archive Search.
    #[serde(
        rename = "storage_account",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub storage_account: Option<Option<String>>,
    /// The Microsoft Entra tenant ID for Archive Search.
    #[serde(
        rename = "tenant_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub tenant_id: Option<Option<String>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AzureStorageDestinationArchiveSearch {
    pub fn new() -> AzureStorageDestinationArchiveSearch {
        AzureStorageDestinationArchiveSearch {
            client_id: None,
            enabled: None,
            reconciled_archive_record_id: None,
            storage_account: None,
            tenant_id: None,
            _unparsed: false,
        }
    }

    pub fn client_id(mut self, value: Option<String>) -> Self {
        self.client_id = Some(value);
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

    pub fn storage_account(mut self, value: Option<String>) -> Self {
        self.storage_account = Some(value);
        self
    }

    pub fn tenant_id(mut self, value: Option<String>) -> Self {
        self.tenant_id = Some(value);
        self
    }
}

impl Default for AzureStorageDestinationArchiveSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for AzureStorageDestinationArchiveSearch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AzureStorageDestinationArchiveSearchVisitor;
        impl<'a> Visitor<'a> for AzureStorageDestinationArchiveSearchVisitor {
            type Value = AzureStorageDestinationArchiveSearch;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut client_id: Option<Option<String>> = None;
                let mut enabled: Option<Option<bool>> = None;
                let mut reconciled_archive_record_id: Option<Option<String>> = None;
                let mut storage_account: Option<Option<String>> = None;
                let mut tenant_id: Option<Option<String>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "client_id" => {
                            client_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reconciledArchiveRecordId" => {
                            reconciled_archive_record_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "storage_account" => {
                            storage_account =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tenant_id" => {
                            tenant_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = AzureStorageDestinationArchiveSearch {
                    client_id,
                    enabled,
                    reconciled_archive_record_id,
                    storage_account,
                    tenant_id,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AzureStorageDestinationArchiveSearchVisitor)
    }
}
