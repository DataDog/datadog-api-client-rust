// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The findings the rule sends notifications for, by finding types and an optional search query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FindingNotificationRuleScope {
    /// The finding types that the notification rule applies to. The rule matches any finding whose type is in the list. At least one is required, and each type may appear only once. Allowed values: `api_security`, `attack_path`, `host_and_container_vulnerability`, `iac_misconfiguration`, `identity_risk`, `library_vulnerability`, `misconfiguration`, `runtime_code_vulnerability`, `secret`, `sensitive_data`, `static_code_vulnerability`, and `workload_activity`.
    #[serde(rename = "finding_types")]
    pub finding_types: Vec<crate::datadogV2::model::FindingNotificationRuleFindingType>,
    /// The search query following the findings search syntax. Severity can be filtered directly in the query, for example `@severity:critical`. When empty, the rule matches all findings of the selected finding types. The `@workflow.*` and `@_dd.*` namespaces and the `@compliance.evaluation` and `@status` fields are not permitted. For a reference of available fields, see the [Security Findings schema documentation](<https://docs.datadoghq.com/security/guide/findings-schema/>).
    #[serde(rename = "query")]
    pub query: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FindingNotificationRuleScope {
    pub fn new(
        finding_types: Vec<crate::datadogV2::model::FindingNotificationRuleFindingType>,
    ) -> FindingNotificationRuleScope {
        FindingNotificationRuleScope {
            finding_types,
            query: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn query(mut self, value: String) -> Self {
        self.query = Some(value);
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

impl<'de> Deserialize<'de> for FindingNotificationRuleScope {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FindingNotificationRuleScopeVisitor;
        impl<'a> Visitor<'a> for FindingNotificationRuleScopeVisitor {
            type Value = FindingNotificationRuleScope;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut finding_types: Option<
                    Vec<crate::datadogV2::model::FindingNotificationRuleFindingType>,
                > = None;
                let mut query: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "finding_types" => {
                            finding_types =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            if v.is_null() {
                                continue;
                            }
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let finding_types =
                    finding_types.ok_or_else(|| M::Error::missing_field("finding_types"))?;

                let content = FindingNotificationRuleScope {
                    finding_types,
                    query,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FindingNotificationRuleScopeVisitor)
    }
}
