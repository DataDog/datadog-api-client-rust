// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of an event pipeline.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventPipelineAttributes {
    /// A description of the pipeline.
    #[serde(rename = "description")]
    pub description: String,
    /// Filter that selects the events a pipeline or category applies to.
    #[serde(rename = "filter")]
    pub filter: crate::datadogV2::model::EventPipelineFilter,
    /// Whether or not the pipeline is enabled.
    #[serde(rename = "is_enabled")]
    pub is_enabled: bool,
    /// Whether the pipeline is a read-only integration pipeline managed by Datadog.
    /// Read-only pipelines can be reordered, but updating or deleting them returns 403.
    #[serde(rename = "is_read_only")]
    pub is_read_only: bool,
    /// Name of the pipeline.
    #[serde(rename = "name")]
    pub name: String,
    /// Ordered list of processors in this pipeline. Processors run in the order listed.
    #[serde(rename = "processors")]
    pub processors: Vec<crate::datadogV2::model::EventPipelineProcessor>,
    /// A list of tags associated with the pipeline.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventPipelineAttributes {
    pub fn new(
        description: String,
        filter: crate::datadogV2::model::EventPipelineFilter,
        is_enabled: bool,
        is_read_only: bool,
        name: String,
        processors: Vec<crate::datadogV2::model::EventPipelineProcessor>,
        tags: Vec<String>,
    ) -> EventPipelineAttributes {
        EventPipelineAttributes {
            description,
            filter,
            is_enabled,
            is_read_only,
            name,
            processors,
            tags,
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

impl<'de> Deserialize<'de> for EventPipelineAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventPipelineAttributesVisitor;
        impl<'a> Visitor<'a> for EventPipelineAttributesVisitor {
            type Value = EventPipelineAttributes;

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
                let mut is_read_only: Option<bool> = None;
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
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filter" => {
                            filter = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_enabled" => {
                            is_enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_read_only" => {
                            is_read_only =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "processors" => {
                            processors = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let filter = filter.ok_or_else(|| M::Error::missing_field("filter"))?;
                let is_enabled = is_enabled.ok_or_else(|| M::Error::missing_field("is_enabled"))?;
                let is_read_only =
                    is_read_only.ok_or_else(|| M::Error::missing_field("is_read_only"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let processors = processors.ok_or_else(|| M::Error::missing_field("processors"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;

                let content = EventPipelineAttributes {
                    description,
                    filter,
                    is_enabled,
                    is_read_only,
                    name,
                    processors,
                    tags,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventPipelineAttributesVisitor)
    }
}
