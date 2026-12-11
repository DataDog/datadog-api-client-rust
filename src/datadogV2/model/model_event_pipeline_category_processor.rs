// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Use the category processor to add a new attribute (without spaces or special characters
/// in the new attribute name) to an event matching a provided search query.
/// Use categories to create groups for an analytical view.
///
/// **Notes**:
///
/// - The query can be done on any event attribute or tag, whether it is a facet or not.
///   Wildcards can also be used inside your query.
/// - Once the event has matched one of the processor queries, it stops.
///   Make sure they are properly ordered in case an event could match several queries.
/// - The names of the categories must be unique.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventPipelineCategoryProcessor {
    /// Array of categories, each with a filter and the `name` value to assign to events that match it.
    #[serde(rename = "categories")]
    pub categories: Vec<crate::datadogV2::model::EventPipelineCategoryProcessorCategory>,
    /// Whether or not the processor is enabled.
    #[serde(rename = "is_enabled")]
    pub is_enabled: Option<bool>,
    /// Name of the processor.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Name of the target attribute whose value is defined by the matching category.
    #[serde(rename = "target")]
    pub target: String,
    /// Type of category processor.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::EventPipelineCategoryProcessorType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventPipelineCategoryProcessor {
    pub fn new(
        categories: Vec<crate::datadogV2::model::EventPipelineCategoryProcessorCategory>,
        target: String,
        type_: crate::datadogV2::model::EventPipelineCategoryProcessorType,
    ) -> EventPipelineCategoryProcessor {
        EventPipelineCategoryProcessor {
            categories,
            is_enabled: None,
            name: None,
            target,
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

impl<'de> Deserialize<'de> for EventPipelineCategoryProcessor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventPipelineCategoryProcessorVisitor;
        impl<'a> Visitor<'a> for EventPipelineCategoryProcessorVisitor {
            type Value = EventPipelineCategoryProcessor;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut categories: Option<
                    Vec<crate::datadogV2::model::EventPipelineCategoryProcessorCategory>,
                > = None;
                let mut is_enabled: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut target: Option<String> = None;
                let mut type_: Option<crate::datadogV2::model::EventPipelineCategoryProcessorType> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "categories" => {
                            categories = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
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
                        "target" => {
                            target = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::EventPipelineCategoryProcessorType::UnparsedObject(_type_) => {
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
                let categories = categories.ok_or_else(|| M::Error::missing_field("categories"))?;
                let target = target.ok_or_else(|| M::Error::missing_field("target"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = EventPipelineCategoryProcessor {
                    categories,
                    is_enabled,
                    name,
                    target,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventPipelineCategoryProcessorVisitor)
    }
}
