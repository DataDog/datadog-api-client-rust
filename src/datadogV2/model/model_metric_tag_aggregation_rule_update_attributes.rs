// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Tag aggregation rule update attributes.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationRuleUpdateAttributes {
    /// Names of the metrics to add. Metrics already in the rule are ignored; the others are skipped as on create.
    #[serde(rename = "metrics_to_add")]
    pub metrics_to_add: Option<Vec<String>>,
    /// Names of the metrics to remove.
    #[serde(rename = "metrics_to_remove")]
    pub metrics_to_remove: Option<Vec<String>>,
    /// New name of the tag aggregation rule. The name is kept when omitted or empty.
    #[serde(rename = "rule_name")]
    pub rule_name: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationRuleUpdateAttributes {
    pub fn new() -> MetricTagAggregationRuleUpdateAttributes {
        MetricTagAggregationRuleUpdateAttributes {
            metrics_to_add: None,
            metrics_to_remove: None,
            rule_name: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn metrics_to_add(mut self, value: Vec<String>) -> Self {
        self.metrics_to_add = Some(value);
        self
    }

    pub fn metrics_to_remove(mut self, value: Vec<String>) -> Self {
        self.metrics_to_remove = Some(value);
        self
    }

    pub fn rule_name(mut self, value: String) -> Self {
        self.rule_name = Some(value);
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

impl Default for MetricTagAggregationRuleUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for MetricTagAggregationRuleUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationRuleUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationRuleUpdateAttributesVisitor {
            type Value = MetricTagAggregationRuleUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut metrics_to_add: Option<Vec<String>> = None;
                let mut metrics_to_remove: Option<Vec<String>> = None;
                let mut rule_name: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "metrics_to_add" => {
                            if v.is_null() {
                                continue;
                            }
                            metrics_to_add =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metrics_to_remove" => {
                            if v.is_null() {
                                continue;
                            }
                            metrics_to_remove =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_name" => {
                            if v.is_null() {
                                continue;
                            }
                            rule_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = MetricTagAggregationRuleUpdateAttributes {
                    metrics_to_add,
                    metrics_to_remove,
                    rule_name,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationRuleUpdateAttributesVisitor)
    }
}
