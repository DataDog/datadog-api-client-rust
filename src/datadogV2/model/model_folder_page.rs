// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Pagination metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FolderPage {
    /// The current page number.
    #[serde(rename = "number")]
    pub number: i64,
    /// The requested page size.
    #[serde(rename = "size")]
    pub size: i64,
    /// The number of notebook folders matching the supplied filters.
    #[serde(rename = "total_count")]
    pub total_count: i64,
    /// The total number of notebook folders matching the supplied filters across all pages.
    #[serde(rename = "total_filtered_count")]
    pub total_filtered_count: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FolderPage {
    pub fn new(number: i64, size: i64, total_count: i64, total_filtered_count: i64) -> FolderPage {
        FolderPage {
            number,
            size,
            total_count,
            total_filtered_count,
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

impl<'de> Deserialize<'de> for FolderPage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FolderPageVisitor;
        impl<'a> Visitor<'a> for FolderPageVisitor {
            type Value = FolderPage;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut number: Option<i64> = None;
                let mut size: Option<i64> = None;
                let mut total_count: Option<i64> = None;
                let mut total_filtered_count: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "number" => {
                            number = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "size" => {
                            size = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total_count" => {
                            total_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total_filtered_count" => {
                            total_filtered_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let number = number.ok_or_else(|| M::Error::missing_field("number"))?;
                let size = size.ok_or_else(|| M::Error::missing_field("size"))?;
                let total_count =
                    total_count.ok_or_else(|| M::Error::missing_field("total_count"))?;
                let total_filtered_count = total_filtered_count
                    .ok_or_else(|| M::Error::missing_field("total_filtered_count"))?;

                let content = FolderPage {
                    number,
                    size,
                    total_count,
                    total_filtered_count,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FolderPageVisitor)
    }
}
