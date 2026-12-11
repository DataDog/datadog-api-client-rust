// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of the event pipeline. The update replaces the whole pipeline:
/// any omitted optional attribute is reset, and omitting `processors` removes every processor.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventPipelineUpdateAttributes {
    /// A description of the pipeline. At most 35,000 characters.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Filter that selects the events a pipeline or category applies to.
    #[serde(rename = "filter")]
    pub filter: Option<crate::datadogV2::model::EventPipelineFilter>,
    /// Whether or not the pipeline is enabled.
    #[serde(rename = "is_enabled")]
    pub is_enabled: Option<bool>,
    /// Name of the pipeline. At most 150 characters.
    #[serde(rename = "name")]
    pub name: String,
    /// Ordered list of processors in this pipeline. Processors run in the order listed.
    #[serde(rename = "processors")]
    pub processors: Option<Vec<crate::datadogV2::model::EventPipelineProcessor>>,
    /// A list of tags associated with the pipeline.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventPipelineUpdateAttributes {
    pub fn new(name: String) -> EventPipelineUpdateAttributes {
        EventPipelineUpdateAttributes {
            description: None,
            filter: None,
            is_enabled: None,
            name,
            processors: None,
            tags: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn filter(mut self, value: crate::datadogV2::model::EventPipelineFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn is_enabled(mut self, value: bool) -> Self {
        self.is_enabled = Some(value);
        self
    }

    pub fn processors(
        mut self,
        value: Vec<crate::datadogV2::model::EventPipelineProcessor>,
    ) -> Self {
        self.processors = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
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

impl<'de> Deserialize<'de> for EventPipelineUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventPipelineUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for EventPipelineUpdateAttributesVisitor {
            type Value = EventPipelineUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut description: Option<String> = None;
                let mut filter: Option<crate::datadogV2::model::EventPipelineFilter> = None;
                let mut is_enabled: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut processors: Option<Vec<crate::datadogV2::model::EventPipelineProcessor>> =
                    None;
                let mut tags: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filter" => {
                            if v.is_null() {
                                continue;
                            }
                            filter = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            is_enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "processors" => {
                            if v.is_null() {
                                continue;
                            }
                            processors = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = EventPipelineUpdateAttributes {
                    description,
                    filter,
                    is_enabled,
                    name,
                    processors,
                    tags,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventPipelineUpdateAttributesVisitor)
    }
}
