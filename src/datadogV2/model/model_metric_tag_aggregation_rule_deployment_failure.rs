// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Agent deployment failure information.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationRuleDeploymentFailure {
    /// Number of Agents that failed to apply the rule.
    #[serde(rename = "failed_agent_count")]
    pub failed_agent_count: i64,
    /// Failure message.
    #[serde(rename = "failure_message")]
    pub failure_message: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationRuleDeploymentFailure {
    pub fn new(
        failed_agent_count: i64,
        failure_message: String,
    ) -> MetricTagAggregationRuleDeploymentFailure {
        MetricTagAggregationRuleDeploymentFailure {
            failed_agent_count,
            failure_message,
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

impl<'de> Deserialize<'de> for MetricTagAggregationRuleDeploymentFailure {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationRuleDeploymentFailureVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationRuleDeploymentFailureVisitor {
            type Value = MetricTagAggregationRuleDeploymentFailure;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut failed_agent_count: Option<i64> = None;
                let mut failure_message: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "failed_agent_count" => {
                            failed_agent_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "failure_message" => {
                            failure_message =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let failed_agent_count = failed_agent_count
                    .ok_or_else(|| M::Error::missing_field("failed_agent_count"))?;
                let failure_message =
                    failure_message.ok_or_else(|| M::Error::missing_field("failure_message"))?;

                let content = MetricTagAggregationRuleDeploymentFailure {
                    failed_agent_count,
                    failure_message,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationRuleDeploymentFailureVisitor)
    }
}
