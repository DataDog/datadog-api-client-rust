// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Existing notebooks and folders to add to the new folder.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FolderCreateRelationships {
    /// Notebook and nested folder resource identifiers for a create, add, or remove operation.
    #[serde(rename = "items")]
    pub items: Option<crate::datadogV2::model::FolderItemsRequest>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FolderCreateRelationships {
    pub fn new() -> FolderCreateRelationships {
        FolderCreateRelationships {
            items: None,
            _unparsed: false,
        }
    }

    pub fn items(mut self, value: crate::datadogV2::model::FolderItemsRequest) -> Self {
        self.items = Some(value);
        self
    }
}

impl Default for FolderCreateRelationships {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for FolderCreateRelationships {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FolderCreateRelationshipsVisitor;
        impl<'a> Visitor<'a> for FolderCreateRelationshipsVisitor {
            type Value = FolderCreateRelationships;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut items: Option<crate::datadogV2::model::FolderItemsRequest> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "items" => {
                            if v.is_null() {
                                continue;
                            }
                            items = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }

                let content = FolderCreateRelationships { items, _unparsed };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FolderCreateRelationshipsVisitor)
    }
}
