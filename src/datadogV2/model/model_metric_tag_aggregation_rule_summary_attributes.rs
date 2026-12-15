// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a tag aggregation rule summary.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationRuleSummaryAttributes {
    /// Number of metrics in the rule. Zero when an update removed every metric.
    #[serde(rename = "count")]
    pub count: i64,
    /// Deployment status of the rule to the Agents.
    /// - `deployed`: every Agent applied the latest version of the rule.
    /// - `in_progress`: the rule changed less than 5 minutes ago and some Agents haven't applied it yet.
    /// - `partially_deployed`: some Agents still hadn't applied the rule 5 minutes after it changed.
    /// - `unknown`: the deployment status couldn't be retrieved.
    #[serde(rename = "deployment_status")]
    pub deployment_status: crate::datadogV2::model::MetricTagAggregationRuleDeploymentStatus,
    /// Name of the tag aggregation rule.
    #[serde(rename = "rule_name")]
    pub rule_name: String,
    /// Handle of the user who last updated the rule.
    #[serde(rename = "updated_by")]
    pub updated_by: String,
    /// When the rule was last updated in Unix seconds.
    #[serde(rename = "updated_timestamp")]
    pub updated_timestamp: i64,
    /// Version of the tag aggregation rule.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationRuleSummaryAttributes {
    pub fn new(
        count: i64,
        deployment_status: crate::datadogV2::model::MetricTagAggregationRuleDeploymentStatus,
        rule_name: String,
        updated_by: String,
        updated_timestamp: i64,
        version: i64,
    ) -> MetricTagAggregationRuleSummaryAttributes {
        MetricTagAggregationRuleSummaryAttributes {
            count,
            deployment_status,
            rule_name,
            updated_by,
            updated_timestamp,
            version,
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

impl<'de> Deserialize<'de> for MetricTagAggregationRuleSummaryAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationRuleSummaryAttributesVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationRuleSummaryAttributesVisitor {
            type Value = MetricTagAggregationRuleSummaryAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut count: Option<i64> = None;
                let mut deployment_status: Option<
                    crate::datadogV2::model::MetricTagAggregationRuleDeploymentStatus,
                > = None;
                let mut rule_name: Option<String> = None;
                let mut updated_by: Option<String> = None;
                let mut updated_timestamp: Option<i64> = None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deployment_status" => {
                            deployment_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _deployment_status) = deployment_status {
                                match _deployment_status {
                                    crate::datadogV2::model::MetricTagAggregationRuleDeploymentStatus::UnparsedObject(_deployment_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "rule_name" => {
                            rule_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_timestamp" => {
                            updated_timestamp =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;
                let deployment_status = deployment_status
                    .ok_or_else(|| M::Error::missing_field("deployment_status"))?;
                let rule_name = rule_name.ok_or_else(|| M::Error::missing_field("rule_name"))?;
                let updated_by = updated_by.ok_or_else(|| M::Error::missing_field("updated_by"))?;
                let updated_timestamp = updated_timestamp
                    .ok_or_else(|| M::Error::missing_field("updated_timestamp"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = MetricTagAggregationRuleSummaryAttributes {
                    count,
                    deployment_status,
                    rule_name,
                    updated_by,
                    updated_timestamp,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationRuleSummaryAttributesVisitor)
    }
}
