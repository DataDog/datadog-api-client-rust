// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Use the aggregation key processor to set the aggregation key of an event, which groups related events
/// together, from the values of up to five event attributes or tags.
///
/// **Notes**:
///
/// - The values of the sources are sorted, joined and hashed, so the order of the sources does not matter.
/// - When none of the sources has a value, the event is left unchanged.
/// - The event's source is added to the key unless `@evt.source_id` is one of the sources.
/// - Alert events are skipped.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventPipelineAggregationKeyProcessor {
    /// Whether or not the processor is enabled.
    #[serde(rename = "is_enabled")]
    pub is_enabled: Option<bool>,
    /// Name of the processor.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// If `true`, replaces an aggregation key the event already has.
    /// If `false`, leaves events that already have an aggregation key unchanged.
    #[serde(rename = "overwrite_existing")]
    pub overwrite_existing: Option<bool>,
    /// Event attributes and tags whose values are hashed into the aggregation key.
    /// Prefix a value with `@` to use an event attribute (for example `@check.name`);
    /// any other value is a tag key (for example `host`). Between 1 and 5 sources are accepted.
    #[serde(rename = "sources")]
    pub sources: Vec<String>,
    /// Type of aggregation key processor.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::EventPipelineAggregationKeyProcessorType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventPipelineAggregationKeyProcessor {
    pub fn new(
        sources: Vec<String>,
        type_: crate::datadogV2::model::EventPipelineAggregationKeyProcessorType,
    ) -> EventPipelineAggregationKeyProcessor {
        EventPipelineAggregationKeyProcessor {
            is_enabled: None,
            name: None,
            overwrite_existing: None,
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

    pub fn overwrite_existing(mut self, value: bool) -> Self {
        self.overwrite_existing = Some(value);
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

impl<'de> Deserialize<'de> for EventPipelineAggregationKeyProcessor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventPipelineAggregationKeyProcessorVisitor;
        impl<'a> Visitor<'a> for EventPipelineAggregationKeyProcessorVisitor {
            type Value = EventPipelineAggregationKeyProcessor;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut is_enabled: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut overwrite_existing: Option<bool> = None;
                let mut sources: Option<Vec<String>> = None;
                let mut type_: Option<
                    crate::datadogV2::model::EventPipelineAggregationKeyProcessorType,
                > = None;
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
                        "overwrite_existing" => {
                            if v.is_null() {
                                continue;
                            }
                            overwrite_existing =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sources" => {
                            sources = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::EventPipelineAggregationKeyProcessorType::UnparsedObject(_type_) => {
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

                let content = EventPipelineAggregationKeyProcessor {
                    is_enabled,
                    name,
                    overwrite_existing,
                    sources,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventPipelineAggregationKeyProcessorVisitor)
    }
}
