// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Tag aggregation rule metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricTagAggregationRuleMeta {
    /// Percentage of Agents with the latest rule.
    #[serde(rename = "agent_coverage_percent")]
    pub agent_coverage_percent: i64,
    /// Number of Agents with the latest rule.
    #[serde(rename = "agents_with_latest_rule_count")]
    pub agents_with_latest_rule_count: i64,
    /// Agent deployment failure information.
    #[serde(rename = "deployment_failure")]
    pub deployment_failure: crate::datadogV2::model::MetricTagAggregationRuleDeploymentFailure,
    /// Deployment status of the rule to the Agents.
    /// - `deployed`: every Agent applied the latest version of the rule.
    /// - `in_progress`: the rule changed less than 5 minutes ago and some Agents haven't applied it yet.
    /// - `partially_deployed`: some Agents still hadn't applied the rule 5 minutes after it changed.
    /// - `unknown`: the deployment status couldn't be retrieved.
    #[serde(rename = "deployment_status")]
    pub deployment_status: crate::datadogV2::model::MetricTagAggregationRuleDeploymentStatus,
    /// Pagination information.
    #[serde(rename = "page")]
    pub page: crate::datadogV2::model::MetricTagAggregationRulePagination,
    /// Name of the tag aggregation rule.
    #[serde(rename = "rule_name")]
    pub rule_name: String,
    /// Total number of Agents.
    #[serde(rename = "total_agent_count")]
    pub total_agent_count: i64,
    /// Handle of the user who last updated the rule.
    #[serde(rename = "updated_by")]
    pub updated_by: String,
    /// When the rule was last updated in Unix seconds.
    #[serde(rename = "updated_timestamp")]
    pub updated_timestamp: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricTagAggregationRuleMeta {
    pub fn new(
        agent_coverage_percent: i64,
        agents_with_latest_rule_count: i64,
        deployment_failure: crate::datadogV2::model::MetricTagAggregationRuleDeploymentFailure,
        deployment_status: crate::datadogV2::model::MetricTagAggregationRuleDeploymentStatus,
        page: crate::datadogV2::model::MetricTagAggregationRulePagination,
        rule_name: String,
        total_agent_count: i64,
        updated_by: String,
        updated_timestamp: i64,
    ) -> MetricTagAggregationRuleMeta {
        MetricTagAggregationRuleMeta {
            agent_coverage_percent,
            agents_with_latest_rule_count,
            deployment_failure,
            deployment_status,
            page,
            rule_name,
            total_agent_count,
            updated_by,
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

impl<'de> Deserialize<'de> for MetricTagAggregationRuleMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricTagAggregationRuleMetaVisitor;
        impl<'a> Visitor<'a> for MetricTagAggregationRuleMetaVisitor {
            type Value = MetricTagAggregationRuleMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut agent_coverage_percent: Option<i64> = None;
                let mut agents_with_latest_rule_count: Option<i64> = None;
                let mut deployment_failure: Option<
                    crate::datadogV2::model::MetricTagAggregationRuleDeploymentFailure,
                > = None;
                let mut deployment_status: Option<
                    crate::datadogV2::model::MetricTagAggregationRuleDeploymentStatus,
                > = None;
                let mut page: Option<crate::datadogV2::model::MetricTagAggregationRulePagination> =
                    None;
                let mut rule_name: Option<String> = None;
                let mut total_agent_count: Option<i64> = None;
                let mut updated_by: Option<String> = None;
                let mut updated_timestamp: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "agent_coverage_percent" => {
                            agent_coverage_percent =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "agents_with_latest_rule_count" => {
                            agents_with_latest_rule_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deployment_failure" => {
                            deployment_failure =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        "page" => {
                            page = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_name" => {
                            rule_name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total_agent_count" => {
                            total_agent_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let agent_coverage_percent = agent_coverage_percent
                    .ok_or_else(|| M::Error::missing_field("agent_coverage_percent"))?;
                let agents_with_latest_rule_count = agents_with_latest_rule_count
                    .ok_or_else(|| M::Error::missing_field("agents_with_latest_rule_count"))?;
                let deployment_failure = deployment_failure
                    .ok_or_else(|| M::Error::missing_field("deployment_failure"))?;
                let deployment_status = deployment_status
                    .ok_or_else(|| M::Error::missing_field("deployment_status"))?;
                let page = page.ok_or_else(|| M::Error::missing_field("page"))?;
                let rule_name = rule_name.ok_or_else(|| M::Error::missing_field("rule_name"))?;
                let total_agent_count = total_agent_count
                    .ok_or_else(|| M::Error::missing_field("total_agent_count"))?;
                let updated_by = updated_by.ok_or_else(|| M::Error::missing_field("updated_by"))?;
                let updated_timestamp = updated_timestamp
                    .ok_or_else(|| M::Error::missing_field("updated_timestamp"))?;

                let content = MetricTagAggregationRuleMeta {
                    agent_coverage_percent,
                    agents_with_latest_rule_count,
                    deployment_failure,
                    deployment_status,
                    page,
                    rule_name,
                    total_agent_count,
                    updated_by,
                    updated_timestamp,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricTagAggregationRuleMetaVisitor)
    }
}
