// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a metric in a tag aggregation rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationRuleMetricAttributes {
    /// Whether `tags` is an exclude list instead of an include list.
    #[serde(rename = "exclude_tags_mode")]
    pub exclude_tags_mode: bool,
    /// Tags the Agent aggregates the metric down to, copied from the metric's tag configuration when the metric was added to the rule. Empty when that tag configuration had no tags. The Agent always keeps `host`.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    /// When the metric was added to the rule in Unix seconds.
    #[serde(rename = "updated_timestamp")]
    pub updated_timestamp: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationRuleMetricAttributes {
    pub fn new(
        exclude_tags_mode: bool,
        tags: Vec<String>,
        updated_timestamp: i64,
    ) -> MetricTagAggregationRuleMetricAttributes {
        MetricTagAggregationRuleMetricAttributes {
            exclude_tags_mode,
            tags,
            updated_timestamp,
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

impl<'de> Deserialize<'de> for MetricTagAggregationRuleMetricAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationRuleMetricAttributesVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationRuleMetricAttributesVisitor {
            type Value = MetricTagAggregationRuleMetricAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut exclude_tags_mode: Option<bool> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut updated_timestamp: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "exclude_tags_mode" => {
                            exclude_tags_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_timestamp" => {
                            updated_timestamp =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let exclude_tags_mode = exclude_tags_mode
                    .ok_or_else(|| M::Error::missing_field("exclude_tags_mode"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;
                let updated_timestamp = updated_timestamp
                    .ok_or_else(|| M::Error::missing_field("updated_timestamp"))?;

                let content = MetricTagAggregationRuleMetricAttributes {
                    exclude_tags_mode,
                    tags,
                    updated_timestamp,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationRuleMetricAttributesVisitor)
    }
}
