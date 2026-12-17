// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The filter configuration and coverage information for a suggestion.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RUMRetentionFilterSuggestionAttributes {
    /// The category that the suggestion appears under.
    #[serde(rename = "category")]
    pub category: crate::datadogV2::model::RUMRetentionFilterSuggestionCategory,
    /// The RUM event type that the suggested filter applies to.
    #[serde(rename = "event_type")]
    pub event_type: crate::datadogV2::model::RUMRetentionFilterSuggestionEventType,
    /// IDs of existing retention filters that cover this suggestion. Omitted when no filter matches
    /// or coverage could not be evaluated.
    #[serde(rename = "matching_retention_filter_ids")]
    pub matching_retention_filter_ids: Option<Vec<String>>,
    /// The suggested filter name.
    #[serde(rename = "name")]
    pub name: String,
    /// The suggested filter query.
    #[serde(rename = "query")]
    pub query: String,
    /// The ID of the existing retention filter targeted by an edit suggestion. Omitted when there is no filter to edit.
    #[serde(rename = "retention_filter_to_edit_id")]
    pub retention_filter_to_edit_id: Option<String>,
    /// The percentage of matching sessions the suggested filter should retain.
    #[serde(rename = "sample_rate")]
    pub sample_rate: f64,
    /// How the suggestion was generated. A `static` suggestion comes from a predefined set.
    /// A `dynamic` suggestion is based on the application's RUM data.
    /// An `edit` suggestion recommends changing the retention rate of an existing filter when one is available.
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::RUMRetentionFilterSuggestionSource,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RUMRetentionFilterSuggestionAttributes {
    pub fn new(
        category: crate::datadogV2::model::RUMRetentionFilterSuggestionCategory,
        event_type: crate::datadogV2::model::RUMRetentionFilterSuggestionEventType,
        name: String,
        query: String,
        sample_rate: f64,
        source: crate::datadogV2::model::RUMRetentionFilterSuggestionSource,
    ) -> RUMRetentionFilterSuggestionAttributes {
        RUMRetentionFilterSuggestionAttributes {
            category,
            event_type,
            matching_retention_filter_ids: None,
            name,
            query,
            retention_filter_to_edit_id: None,
            sample_rate,
            source,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn matching_retention_filter_ids(mut self, value: Vec<String>) -> Self {
        self.matching_retention_filter_ids = Some(value);
        self
    }

    pub fn retention_filter_to_edit_id(mut self, value: String) -> Self {
        self.retention_filter_to_edit_id = Some(value);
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

impl<'de> Deserialize<'de> for RUMRetentionFilterSuggestionAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RUMRetentionFilterSuggestionAttributesVisitor;
        impl<'a> Visitor<'a> for RUMRetentionFilterSuggestionAttributesVisitor {
            type Value = RUMRetentionFilterSuggestionAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<
                    crate::datadogV2::model::RUMRetentionFilterSuggestionCategory,
                > = None;
                let mut event_type: Option<
                    crate::datadogV2::model::RUMRetentionFilterSuggestionEventType,
                > = None;
                let mut matching_retention_filter_ids: Option<Vec<String>> = None;
                let mut name: Option<String> = None;
                let mut query: Option<String> = None;
                let mut retention_filter_to_edit_id: Option<String> = None;
                let mut sample_rate: Option<f64> = None;
                let mut source: Option<
                    crate::datadogV2::model::RUMRetentionFilterSuggestionSource,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "category" => {
                            category = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _category) = category {
                                match _category {
                                    crate::datadogV2::model::RUMRetentionFilterSuggestionCategory::UnparsedObject(_category) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "event_type" => {
                            event_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _event_type) = event_type {
                                match _event_type {
                                    crate::datadogV2::model::RUMRetentionFilterSuggestionEventType::UnparsedObject(_event_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "matching_retention_filter_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            matching_retention_filter_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "retention_filter_to_edit_id" => {
                            if v.is_null() {
                                continue;
                            }
                            retention_filter_to_edit_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sample_rate" => {
                            sample_rate =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::RUMRetentionFilterSuggestionSource::UnparsedObject(_source) => {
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
                let category = category.ok_or_else(|| M::Error::missing_field("category"))?;
                let event_type = event_type.ok_or_else(|| M::Error::missing_field("event_type"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let sample_rate =
                    sample_rate.ok_or_else(|| M::Error::missing_field("sample_rate"))?;
                let source = source.ok_or_else(|| M::Error::missing_field("source"))?;

                let content = RUMRetentionFilterSuggestionAttributes {
                    category,
                    event_type,
                    matching_retention_filter_ids,
                    name,
                    query,
                    retention_filter_to_edit_id,
                    sample_rate,
                    source,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RUMRetentionFilterSuggestionAttributesVisitor)
    }
}
