// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Create a new Cloud Workload Security Agent rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CloudWorkloadSecurityAgentRuleCreateAttributes {
    /// The array of actions the rule can perform if triggered
    #[serde(
        rename = "actions",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub actions: Option<Option<Vec<crate::datadogV2::model::CloudWorkloadSecurityAgentRuleAction>>>,
    /// Constrain the rule to specific versions of the Datadog Agent.
    #[serde(rename = "agent_version")]
    pub agent_version: Option<String>,
    /// The description of the Agent rule, at most 1000 characters long.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// The disabled policies that the rule belongs to. Cannot be combined with `policy_id`.
    #[serde(rename = "disabled")]
    pub disabled: Option<Vec<String>>,
    /// Whether the Agent rule is enabled.
    /// Without `monitoring` or `disabled`, it applies to the policy set by `policy_id` (or the `CWS_CUSTOM-canary`
    /// policy). When not set, the rule is created disabled, unless it has a `kill` or `network_filter` action
    /// that is not disabled.
    /// With `monitoring` or `disabled`, the rule is enabled in the `monitoring` policies and disabled in the
    /// `disabled` policies when `enabled` is not set or is `true`; `false` disables it in every listed policy.
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// The rate limiting duration of the Agent rule, in nanoseconds.
    #[serde(rename = "every")]
    pub every: Option<i64>,
    /// The SECL expression of the Agent rule, at most 4096 characters long. See [Agent expressions](<https://docs.datadoghq.com/security/workload_protection/agent_expressions/>).
    #[serde(rename = "expression")]
    pub expression: String,
    /// The platforms the Agent rule is supported on. At most one filter is allowed: `os == "linux"` or `os ==
    /// "windows"`,
    /// optionally combined with conditions as `(<conditions>) && (os == "linux")`. Defaults to `os == "linux"`.
    #[serde(rename = "filters")]
    pub filters: Option<Vec<String>>,
    /// The group of rules the Agent rule belongs to. It can only contain alphanumeric characters and underscores, and is at most 255 characters long.
    #[serde(rename = "group_id")]
    pub group_id: Option<String>,
    /// The monitoring policies that the rule belongs to. Cannot be combined with `policy_id`.
    #[serde(rename = "monitoring")]
    pub monitoring: Option<Vec<String>>,
    /// The name of the Agent rule. It can only contain alphanumeric characters and underscores, and is at most 255
    /// characters long.
    /// It must be unique: a name already used by another rule, ignoring case, returns a `400` error.
    #[serde(rename = "name")]
    pub name: String,
    /// The ID of the policy where the Agent rule is saved. Cannot be combined with `monitoring` or `disabled`.
    /// An unknown policy ID returns a `404` error.
    #[serde(rename = "policy_id")]
    pub policy_id: Option<String>,
    /// The list of product tags associated with the rule.
    #[serde(rename = "product_tags")]
    pub product_tags: Option<Vec<String>>,
    /// Whether the rule is silent.
    #[serde(rename = "silent")]
    pub silent: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CloudWorkloadSecurityAgentRuleCreateAttributes {
    pub fn new(expression: String, name: String) -> CloudWorkloadSecurityAgentRuleCreateAttributes {
        CloudWorkloadSecurityAgentRuleCreateAttributes {
            actions: None,
            agent_version: None,
            description: None,
            disabled: None,
            enabled: None,
            every: None,
            expression,
            filters: None,
            group_id: None,
            monitoring: None,
            name,
            policy_id: None,
            product_tags: None,
            silent: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn actions(
        mut self,
        value: Option<Vec<crate::datadogV2::model::CloudWorkloadSecurityAgentRuleAction>>,
    ) -> Self {
        self.actions = Some(value);
        self
    }

    pub fn agent_version(mut self, value: String) -> Self {
        self.agent_version = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn disabled(mut self, value: Vec<String>) -> Self {
        self.disabled = Some(value);
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn every(mut self, value: i64) -> Self {
        self.every = Some(value);
        self
    }

    pub fn filters(mut self, value: Vec<String>) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn group_id(mut self, value: String) -> Self {
        self.group_id = Some(value);
        self
    }

    pub fn monitoring(mut self, value: Vec<String>) -> Self {
        self.monitoring = Some(value);
        self
    }

    pub fn policy_id(mut self, value: String) -> Self {
        self.policy_id = Some(value);
        self
    }

    pub fn product_tags(mut self, value: Vec<String>) -> Self {
        self.product_tags = Some(value);
        self
    }

    pub fn silent(mut self, value: bool) -> Self {
        self.silent = Some(value);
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

impl<'de> Deserialize<'de> for CloudWorkloadSecurityAgentRuleCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CloudWorkloadSecurityAgentRuleCreateAttributesVisitor;
        impl<'a> Visitor<'a> for CloudWorkloadSecurityAgentRuleCreateAttributesVisitor {
            type Value = CloudWorkloadSecurityAgentRuleCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut actions: Option<
                    Option<Vec<crate::datadogV2::model::CloudWorkloadSecurityAgentRuleAction>>,
                > = None;
                let mut agent_version: Option<String> = None;
                let mut description: Option<String> = None;
                let mut disabled: Option<Vec<String>> = None;
                let mut enabled: Option<bool> = None;
                let mut every: Option<i64> = None;
                let mut expression: Option<String> = None;
                let mut filters: Option<Vec<String>> = None;
                let mut group_id: Option<String> = None;
                let mut monitoring: Option<Vec<String>> = None;
                let mut name: Option<String> = None;
                let mut policy_id: Option<String> = None;
                let mut product_tags: Option<Vec<String>> = None;
                let mut silent: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "actions" => {
                            actions = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "agent_version" => {
                            if v.is_null() {
                                continue;
                            }
                            agent_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "disabled" => {
                            if v.is_null() {
                                continue;
                            }
                            disabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "every" => {
                            if v.is_null() {
                                continue;
                            }
                            every = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expression" => {
                            expression = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filters" => {
                            if v.is_null() {
                                continue;
                            }
                            filters = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_id" => {
                            if v.is_null() {
                                continue;
                            }
                            group_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "monitoring" => {
                            if v.is_null() {
                                continue;
                            }
                            monitoring = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "policy_id" => {
                            if v.is_null() {
                                continue;
                            }
                            policy_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "product_tags" => {
                            if v.is_null() {
                                continue;
                            }
                            product_tags =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "silent" => {
                            if v.is_null() {
                                continue;
                            }
                            silent = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let expression = expression.ok_or_else(|| M::Error::missing_field("expression"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = CloudWorkloadSecurityAgentRuleCreateAttributes {
                    actions,
                    agent_version,
                    description,
                    disabled,
                    enabled,
                    every,
                    expression,
                    filters,
                    group_id,
                    monitoring,
                    name,
                    policy_id,
                    product_tags,
                    silent,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CloudWorkloadSecurityAgentRuleCreateAttributesVisitor)
    }
}
