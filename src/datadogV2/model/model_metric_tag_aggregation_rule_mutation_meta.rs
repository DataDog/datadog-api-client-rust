// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Metrics skipped by a create or update of a tag aggregation rule. Counts and messages are omitted when no metric was skipped for that reason.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationRuleMutationMeta {
    /// Number of requested metrics skipped because they have no tag configuration.
    #[serde(rename = "metrics_without_config_count")]
    pub metrics_without_config_count: Option<i64>,
    /// Message about the metrics skipped for having no tag configuration.
    #[serde(rename = "metrics_without_config_message")]
    pub metrics_without_config_message: Option<String>,
    /// Number of requested metrics skipped because they are not distributions or rates submitted through the Datadog Agent.
    #[serde(rename = "unsupported_metric_type_count")]
    pub unsupported_metric_type_count: Option<i64>,
    /// Message about the metrics skipped for their type or origin.
    #[serde(rename = "unsupported_metric_type_message")]
    pub unsupported_metric_type_message: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationRuleMutationMeta {
    pub fn new() -> MetricTagAggregationRuleMutationMeta {
        MetricTagAggregationRuleMutationMeta {
            metrics_without_config_count: None,
            metrics_without_config_message: None,
            unsupported_metric_type_count: None,
            unsupported_metric_type_message: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn metrics_without_config_count(mut self, value: i64) -> Self {
        self.metrics_without_config_count = Some(value);
        self
    }

    pub fn metrics_without_config_message(mut self, value: String) -> Self {
        self.metrics_without_config_message = Some(value);
        self
    }

    pub fn unsupported_metric_type_count(mut self, value: i64) -> Self {
        self.unsupported_metric_type_count = Some(value);
        self
    }

    pub fn unsupported_metric_type_message(mut self, value: String) -> Self {
        self.unsupported_metric_type_message = Some(value);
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

impl Default for MetricTagAggregationRuleMutationMeta {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for MetricTagAggregationRuleMutationMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationRuleMutationMetaVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationRuleMutationMetaVisitor {
            type Value = MetricTagAggregationRuleMutationMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut metrics_without_config_count: Option<i64> = None;
                let mut metrics_without_config_message: Option<String> = None;
                let mut unsupported_metric_type_count: Option<i64> = None;
                let mut unsupported_metric_type_message: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "metrics_without_config_count" => {
                            if v.is_null() {
                                continue;
                            }
                            metrics_without_config_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metrics_without_config_message" => {
                            if v.is_null() {
                                continue;
                            }
                            metrics_without_config_message =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "unsupported_metric_type_count" => {
                            if v.is_null() {
                                continue;
                            }
                            unsupported_metric_type_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "unsupported_metric_type_message" => {
                            if v.is_null() {
                                continue;
                            }
                            unsupported_metric_type_message =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = MetricTagAggregationRuleMutationMeta {
                    metrics_without_config_count,
                    metrics_without_config_message,
                    unsupported_metric_type_count,
                    unsupported_metric_type_message,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationRuleMutationMetaVisitor)
    }
}
