// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Use the VRL processor to transform events with a [Vector Remap Language (VRL)](<https://vector.dev/docs/reference/vrl/>) program.
/// The script runs against each event that matches the pipeline filter and can read, add,
/// modify, or remove event attributes.
///
/// **Notes**:
///
/// - The VRL processor is available only to organizations that have it enabled.
///   Other organizations receive a `400` response when they send a pipeline that contains it.
/// - The script is compiled when the pipeline is saved. The API returns a `400` response if the script
///   does not compile, or if it writes to or deletes reserved event fields.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventPipelineVrlProcessor {
    /// Whether or not the processor is enabled.
    #[serde(rename = "is_enabled")]
    pub is_enabled: Option<bool>,
    /// Name of the processor.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The Vector Remap Language (VRL) program to run against each matching event.
    /// The script must contain at least one non-blank character and can be at most 9,997 bytes when UTF-8 encoded.
    #[serde(rename = "script")]
    pub script: String,
    /// Type of VRL processor.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::EventPipelineVrlProcessorType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventPipelineVrlProcessor {
    pub fn new(
        script: String,
        type_: crate::datadogV2::model::EventPipelineVrlProcessorType,
    ) -> EventPipelineVrlProcessor {
        EventPipelineVrlProcessor {
            is_enabled: None,
            name: None,
            script,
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

impl<'de> Deserialize<'de> for EventPipelineVrlProcessor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventPipelineVrlProcessorVisitor;
        impl<'a> Visitor<'a> for EventPipelineVrlProcessorVisitor {
            type Value = EventPipelineVrlProcessor;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut is_enabled: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut script: Option<String> = None;
                let mut type_: Option<crate::datadogV2::model::EventPipelineVrlProcessorType> =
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
                        "script" => {
                            script = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::EventPipelineVrlProcessorType::UnparsedObject(_type_) => {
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
                let script = script.ok_or_else(|| M::Error::missing_field("script"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = EventPipelineVrlProcessor {
                    is_enabled,
                    name,
                    script,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventPipelineVrlProcessorVisitor)
    }
}
