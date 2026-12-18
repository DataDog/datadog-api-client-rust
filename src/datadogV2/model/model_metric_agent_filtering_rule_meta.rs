// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Agent filtering rule metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricAgentFilteringRuleMeta {
    /// Percentage of Agents with the latest rule.
    #[serde(rename = "agent_coverage_percent")]
    pub agent_coverage_percent: i64,
    /// Number of Agents with the latest rule.
    #[serde(rename = "agents_with_latest_rule_count")]
    pub agents_with_latest_rule_count: i64,
    /// Agent deployment failure information.
    #[serde(rename = "deployment_failure")]
    pub deployment_failure: crate::datadogV2::model::MetricAgentFilteringDeploymentFailure,
    /// Deployment status of the Agent rule.
    #[serde(rename = "deployment_status")]
    pub deployment_status: String,
    /// Where the rule is enforced: `agent` or `server`.
    #[serde(rename = "enforcement")]
    pub enforcement: String,
    /// Time the rule was last modified.
    #[serde(rename = "modified_at")]
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// Handle of the user who last modified the rule.
    #[serialize_always]
    #[serde(rename = "modified_by_handle")]
    pub modified_by_handle: Option<String>,
    /// Name of the filtering rule.
    #[serde(rename = "name")]
    pub name: String,
    /// Pagination information.
    #[serde(rename = "page")]
    pub page: crate::datadogV2::model::MetricFilteringPagination,
    /// Total number of Agents.
    #[serde(rename = "total_agent_count")]
    pub total_agent_count: i64,
    /// Version of the filtering rule.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricAgentFilteringRuleMeta {
    pub fn new(
        agent_coverage_percent: i64,
        agents_with_latest_rule_count: i64,
        deployment_failure: crate::datadogV2::model::MetricAgentFilteringDeploymentFailure,
        deployment_status: String,
        enforcement: String,
        modified_at: chrono::DateTime<chrono::Utc>,
        modified_by_handle: Option<String>,
        name: String,
        page: crate::datadogV2::model::MetricFilteringPagination,
        total_agent_count: i64,
        version: i64,
    ) -> MetricAgentFilteringRuleMeta {
        MetricAgentFilteringRuleMeta {
            agent_coverage_percent,
            agents_with_latest_rule_count,
            deployment_failure,
            deployment_status,
            enforcement,
            modified_at,
            modified_by_handle,
            name,
            page,
            total_agent_count,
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

impl<'de> Deserialize<'de> for MetricAgentFilteringRuleMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricAgentFilteringRuleMetaVisitor;
        impl<'a> Visitor<'a> for MetricAgentFilteringRuleMetaVisitor {
            type Value = MetricAgentFilteringRuleMeta;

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
                    crate::datadogV2::model::MetricAgentFilteringDeploymentFailure,
                > = None;
                let mut deployment_status: Option<String> = None;
                let mut enforcement: Option<String> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut modified_by_handle: Option<Option<String>> = None;
                let mut name: Option<String> = None;
                let mut page: Option<crate::datadogV2::model::MetricFilteringPagination> = None;
                let mut total_agent_count: Option<i64> = None;
                let mut version: Option<i64> = None;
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
                        }
                        "enforcement" => {
                            enforcement =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_by_handle" => {
                            modified_by_handle =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "page" => {
                            page = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total_agent_count" => {
                            total_agent_count =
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
                let agent_coverage_percent = agent_coverage_percent
                    .ok_or_else(|| M::Error::missing_field("agent_coverage_percent"))?;
                let agents_with_latest_rule_count = agents_with_latest_rule_count
                    .ok_or_else(|| M::Error::missing_field("agents_with_latest_rule_count"))?;
                let deployment_failure = deployment_failure
                    .ok_or_else(|| M::Error::missing_field("deployment_failure"))?;
                let deployment_status = deployment_status
                    .ok_or_else(|| M::Error::missing_field("deployment_status"))?;
                let enforcement =
                    enforcement.ok_or_else(|| M::Error::missing_field("enforcement"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let modified_by_handle = modified_by_handle
                    .ok_or_else(|| M::Error::missing_field("modified_by_handle"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let page = page.ok_or_else(|| M::Error::missing_field("page"))?;
                let total_agent_count = total_agent_count
                    .ok_or_else(|| M::Error::missing_field("total_agent_count"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = MetricAgentFilteringRuleMeta {
                    agent_coverage_percent,
                    agents_with_latest_rule_count,
                    deployment_failure,
                    deployment_status,
                    enforcement,
                    modified_at,
                    modified_by_handle,
                    name,
                    page,
                    total_agent_count,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricAgentFilteringRuleMetaVisitor)
    }
}
