// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Use this processor if you want to assign some attributes as the official status.
///
/// Each incoming status value is mapped as follows.
///
///   - Integers from 0 to 7 map to the Syslog severity standards
///   - Strings beginning with `emerg` or f (case-insensitive) map to `emerg` (0)
///   - Strings beginning with `a` (case-insensitive) map to `alert` (1)
///   - Strings beginning with `c` (case-insensitive) map to `critical` (2)
///   - Strings beginning with `err` (case-insensitive) map to `error` (3)
///   - Strings beginning with `w` (case-insensitive) map to `warning` (4)
///   - Strings beginning with `n` (case-insensitive) map to `notice` (5)
///   - Strings beginning with `i` (case-insensitive) map to `info` (6)
///   - Strings beginning with `d`, `trace` or `verbose` (case-insensitive) map to `debug` (7)
///   - Strings beginning with `o` or matching `OK` or `Success` (case-insensitive) map to OK
///   - All others map to `info` (6)
///
///   **Note:** If multiple status remapper processors can be applied to a given event,
///   only the first one (according to the pipelines order) is taken into account.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventPipelineStatusRemapper {
    /// Whether or not the processor is enabled.
    #[serde(rename = "is_enabled")]
    pub is_enabled: Option<bool>,
    /// Name of the processor.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Array of source attributes.
    #[serde(rename = "sources")]
    pub sources: Vec<String>,
    /// Type of status remapper.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::EventPipelineStatusRemapperType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventPipelineStatusRemapper {
    pub fn new(
        sources: Vec<String>,
        type_: crate::datadogV2::model::EventPipelineStatusRemapperType,
    ) -> EventPipelineStatusRemapper {
        EventPipelineStatusRemapper {
            is_enabled: None,
            name: None,
            sources,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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

impl<'de> Deserialize<'de> for EventPipelineStatusRemapper {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventPipelineStatusRemapperVisitor;
        impl<'a> Visitor<'a> for EventPipelineStatusRemapperVisitor {
            type Value = EventPipelineStatusRemapper;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut is_enabled: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut sources: Option<Vec<String>> = None;
                let mut type_: Option<crate::datadogV2::model::EventPipelineStatusRemapperType> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "is_enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            is_enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sources" => {
                            sources = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::EventPipelineStatusRemapperType::UnparsedObject(_type_) => {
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
                let sources = sources.ok_or_else(|| M::Error::missing_field("sources"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = EventPipelineStatusRemapper {
                    is_enabled,
                    name,
                    sources,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventPipelineStatusRemapperVisitor)
    }
}
