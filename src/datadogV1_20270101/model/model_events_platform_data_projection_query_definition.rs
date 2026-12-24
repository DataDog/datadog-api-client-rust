// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Non-aggregated query over events platform data, matching data points directly
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventsPlatformDataProjectionQueryDefinition {
    /// Sources accepted by the legacy point and scatter data-projection request shape. The shared
    /// editor and point-fetch path require Formula-compatible event sources; native Advanced Query
    /// projection requests are modeled separately where supported.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::LegacyFormulaBackedDataProjectionSource,
    /// The indexes in which to search for events (logs-specific)
    #[serde(rename = "indexes")]
    pub indexes: Option<Vec<String>>,
    /// search string - events platform syntax
    #[serde(rename = "query_string")]
    pub query_string: String,
    /// Storage Type.
    #[serde(rename = "storage")]
    pub storage: Option<crate::datadogV1_20270101::model::StorageType>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventsPlatformDataProjectionQueryDefinition {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::LegacyFormulaBackedDataProjectionSource,
        query_string: String,
    ) -> EventsPlatformDataProjectionQueryDefinition {
        EventsPlatformDataProjectionQueryDefinition {
            data_source,
            indexes: None,
            query_string,
            storage: None,
            _unparsed: false,
        }
    }

    pub fn indexes(mut self, value: Vec<String>) -> Self {
        self.indexes = Some(value);
        self
    }

    pub fn storage(mut self, value: crate::datadogV1_20270101::model::StorageType) -> Self {
        self.storage = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for EventsPlatformDataProjectionQueryDefinition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventsPlatformDataProjectionQueryDefinitionVisitor;
        impl<'a> Visitor<'a> for EventsPlatformDataProjectionQueryDefinitionVisitor {
            type Value = EventsPlatformDataProjectionQueryDefinition;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::LegacyFormulaBackedDataProjectionSource,
                > = None;
                let mut indexes: Option<Vec<String>> = None;
                let mut query_string: Option<String> = None;
                let mut storage: Option<crate::datadogV1_20270101::model::StorageType> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::LegacyFormulaBackedDataProjectionSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "indexes" => {
                            if v.is_null() {
                                continue;
                            }
                            indexes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_string" => {
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "storage" => {
                            if v.is_null() {
                                continue;
                            }
                            storage = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _storage) = storage {
                                match _storage {
                                    crate::datadogV1_20270101::model::StorageType::UnparsedObject(_storage) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let query_string =
                    query_string.ok_or_else(|| M::Error::missing_field("query_string"))?;

                let content = EventsPlatformDataProjectionQueryDefinition {
                    data_source,
                    indexes,
                    query_string,
                    storage,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventsPlatformDataProjectionQueryDefinitionVisitor)
    }
}
