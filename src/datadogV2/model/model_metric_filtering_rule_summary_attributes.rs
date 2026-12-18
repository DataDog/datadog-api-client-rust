// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a combined filtering rule summary.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricFilteringRuleSummaryAttributes {
    /// Number of configured entries of all four entry types (metric names; prefixes; except prefixes; except metric names). Configured entries and not expanded matches; equals the single-rule meta.page.total_filtered_count without filters or search.
    #[serde(rename = "count")]
    pub count: i64,
    /// Deployment status of the Agent rule. Agent rows only.
    #[serde(rename = "deployment_status")]
    pub deployment_status: Option<String>,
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
    /// Version of the filtering rule.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricFilteringRuleSummaryAttributes {
    pub fn new(
        count: i64,
        enforcement: String,
        modified_at: chrono::DateTime<chrono::Utc>,
        modified_by_handle: Option<String>,
        name: String,
        version: i64,
    ) -> MetricFilteringRuleSummaryAttributes {
        MetricFilteringRuleSummaryAttributes {
            count,
            deployment_status: None,
            enforcement,
            modified_at,
            modified_by_handle,
            name,
            version,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn deployment_status(mut self, value: String) -> Self {
        self.deployment_status = Some(value);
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

impl<'de> Deserialize<'de> for MetricFilteringRuleSummaryAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricFilteringRuleSummaryAttributesVisitor;
        impl<'a> Visitor<'a> for MetricFilteringRuleSummaryAttributesVisitor {
            type Value = MetricFilteringRuleSummaryAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut count: Option<i64> = None;
                let mut deployment_status: Option<String> = None;
                let mut enforcement: Option<String> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut modified_by_handle: Option<Option<String>> = None;
                let mut name: Option<String> = None;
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
                            if v.is_null() {
                                continue;
                            }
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
                let enforcement =
                    enforcement.ok_or_else(|| M::Error::missing_field("enforcement"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let modified_by_handle = modified_by_handle
                    .ok_or_else(|| M::Error::missing_field("modified_by_handle"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = MetricFilteringRuleSummaryAttributes {
                    count,
                    deployment_status,
                    enforcement,
                    modified_at,
                    modified_by_handle,
                    name,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricFilteringRuleSummaryAttributesVisitor)
    }
}
