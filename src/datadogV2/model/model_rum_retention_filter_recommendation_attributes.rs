// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The filter configuration and coverage information for a recommendation.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RUMRetentionFilterRecommendationAttributes {
    /// The category in which the recommendation is displayed.
    #[serde(rename = "category")]
    pub category: crate::datadogV2::model::RUMRetentionFilterRecommendationCategory,
    /// The RUM event type that the suggested filter applies to.
    #[serde(rename = "event_type")]
    pub event_type: crate::datadogV2::model::RUMRetentionFilterRecommendationEventType,
    /// IDs of existing retention filters that cover this recommendation. Omitted when no filter
    /// matches or coverage could not be evaluated. Check `meta.warnings` before concluding that
    /// a recommendation is uncovered.
    #[serde(rename = "matching_retention_filter_ids")]
    pub matching_retention_filter_ids: Option<Vec<String>>,
    /// The suggested filter name.
    #[serde(rename = "name")]
    pub name: String,
    /// The suggested filter query.
    #[serde(rename = "query")]
    pub query: String,
    /// The percentage of matching events the recommended filter should retain.
    #[serde(rename = "sample_rate")]
    pub sample_rate: f64,
    /// Whether the recommendation is static or based on the application's RUM data.
    #[serde(rename = "source")]
    pub source: crate::datadogV2::model::RUMRetentionFilterRecommendationSource,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RUMRetentionFilterRecommendationAttributes {
    pub fn new(
        category: crate::datadogV2::model::RUMRetentionFilterRecommendationCategory,
        event_type: crate::datadogV2::model::RUMRetentionFilterRecommendationEventType,
        name: String,
        query: String,
        sample_rate: f64,
        source: crate::datadogV2::model::RUMRetentionFilterRecommendationSource,
    ) -> RUMRetentionFilterRecommendationAttributes {
        RUMRetentionFilterRecommendationAttributes {
            category,
            event_type,
            matching_retention_filter_ids: None,
            name,
            query,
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

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for RUMRetentionFilterRecommendationAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RUMRetentionFilterRecommendationAttributesVisitor;
        impl<'a> Visitor<'a> for RUMRetentionFilterRecommendationAttributesVisitor {
            type Value = RUMRetentionFilterRecommendationAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut category: Option<
                    crate::datadogV2::model::RUMRetentionFilterRecommendationCategory,
                > = None;
                let mut event_type: Option<
                    crate::datadogV2::model::RUMRetentionFilterRecommendationEventType,
                > = None;
                let mut matching_retention_filter_ids: Option<Vec<String>> = None;
                let mut name: Option<String> = None;
                let mut query: Option<String> = None;
                let mut sample_rate: Option<f64> = None;
                let mut source: Option<
                    crate::datadogV2::model::RUMRetentionFilterRecommendationSource,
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
                                    crate::datadogV2::model::RUMRetentionFilterRecommendationCategory::UnparsedObject(_category) => {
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
                                    crate::datadogV2::model::RUMRetentionFilterRecommendationEventType::UnparsedObject(_event_type) => {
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
                        "sample_rate" => {
                            sample_rate =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _source) = source {
                                match _source {
                                    crate::datadogV2::model::RUMRetentionFilterRecommendationSource::UnparsedObject(_source) => {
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

                let content = RUMRetentionFilterRecommendationAttributes {
                    category,
                    event_type,
                    matching_retention_filter_ids,
                    name,
                    query,
                    sample_rate,
                    source,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RUMRetentionFilterRecommendationAttributesVisitor)
    }
}
