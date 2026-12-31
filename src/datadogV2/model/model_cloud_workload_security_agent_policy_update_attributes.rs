// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Update an existing Cloud Workload Security Agent policy
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CloudWorkloadSecurityAgentPolicyUpdateAttributes {
    /// The description of the policy
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Whether the policy is enabled
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// The host tags defining where this policy is deployed.
    /// Deprecated: use `hostTagsLists` instead. `hostTags` and `hostTagsLists` cannot both be set.
    #[deprecated]
    #[serde(rename = "hostTags")]
    pub host_tags: Option<Vec<String>>,
    /// The host tags defining where this policy is deployed, the inner values are linked with AND, the outer values
    /// are linked with OR.
    /// `hostTags` and `hostTagsLists` cannot both be set.
    #[serde(rename = "hostTagsLists")]
    pub host_tags_lists: Option<Vec<Vec<String>>>,
    /// The name of the policy. It must be unique: a name already used by another policy returns a `400` error.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The new status of rules in the policy. Each rule ID can appear only once.
    /// A rule of another custom policy that is not in this policy yet is added to it.
    #[serde(rename = "rules")]
    pub rules:
        Option<Vec<crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyRuleStatusUpdate>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CloudWorkloadSecurityAgentPolicyUpdateAttributes {
    pub fn new() -> CloudWorkloadSecurityAgentPolicyUpdateAttributes {
        #[allow(deprecated)]
        CloudWorkloadSecurityAgentPolicyUpdateAttributes {
            description: None,
            enabled: None,
            host_tags: None,
            host_tags_lists: None,
            name: None,
            rules: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn host_tags(mut self, value: Vec<String>) -> Self {
        self.host_tags = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn host_tags_lists(mut self, value: Vec<Vec<String>>) -> Self {
        self.host_tags_lists = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn rules(
        mut self,
        value: Vec<crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyRuleStatusUpdate>,
    ) -> Self {
        self.rules = Some(value);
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

impl Default for CloudWorkloadSecurityAgentPolicyUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for CloudWorkloadSecurityAgentPolicyUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CloudWorkloadSecurityAgentPolicyUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for CloudWorkloadSecurityAgentPolicyUpdateAttributesVisitor {
            type Value = CloudWorkloadSecurityAgentPolicyUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut description: Option<String> = None;
                let mut enabled: Option<bool> = None;
                let mut host_tags: Option<Vec<String>> = None;
                let mut host_tags_lists: Option<Vec<Vec<String>>> = None;
                let mut name: Option<String> = None;
                let mut rules: Option<
                    Vec<crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyRuleStatusUpdate>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "hostTags" => {
                            if v.is_null() {
                                continue;
                            }
                            host_tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "hostTagsLists" => {
                            if v.is_null() {
                                continue;
                            }
                            host_tags_lists =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rules" => {
                            if v.is_null() {
                                continue;
                            }
                            rules = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                #[allow(deprecated)]
                let content = CloudWorkloadSecurityAgentPolicyUpdateAttributes {
                    description,
                    enabled,
                    host_tags,
                    host_tags_lists,
                    name,
                    rules,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CloudWorkloadSecurityAgentPolicyUpdateAttributesVisitor)
    }
}
