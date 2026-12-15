// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Tag aggregation rule create attributes.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationRuleCreateAttributes {
    /// Names of the metrics to aggregate. Only distributions and rates submitted through the Datadog Agent, with a tag configuration, are added; the others are skipped and counted in the response.
    #[serde(rename = "metric_names")]
    pub metric_names: Vec<String>,
    /// Name of the tag aggregation rule.
    #[serde(rename = "rule_name")]
    pub rule_name: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationRuleCreateAttributes {
    pub fn new(
        metric_names: Vec<String>,
        rule_name: String,
    ) -> MetricTagAggregationRuleCreateAttributes {
        MetricTagAggregationRuleCreateAttributes {
            metric_names,
            rule_name,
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

impl<'de> Deserialize<'de> for MetricTagAggregationRuleCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationRuleCreateAttributesVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationRuleCreateAttributesVisitor {
            type Value = MetricTagAggregationRuleCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut metric_names: Option<Vec<String>> = None;
                let mut rule_name: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "metric_names" => {
                            metric_names =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_name" => {
                            rule_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let metric_names =
                    metric_names.ok_or_else(|| M::Error::missing_field("metric_names"))?;
                let rule_name = rule_name.ok_or_else(|| M::Error::missing_field("rule_name"))?;

                let content = MetricTagAggregationRuleCreateAttributes {
                    metric_names,
                    rule_name,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationRuleCreateAttributesVisitor)
    }
}
