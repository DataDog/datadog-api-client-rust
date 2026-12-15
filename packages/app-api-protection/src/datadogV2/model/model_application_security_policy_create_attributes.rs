// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Create a new WAF policy.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityPolicyCreateAttributes {
    /// When creating a new policy, clone the policy indicated by this identifier. The new policy copies the base policy's protection presets. For a custom base policy, it also copies the description, version, and rule overrides. Fields sent in the request override the copied values. The base policy's scope is not copied. An unknown identifier returns a `404` error.
    #[serde(rename = "basedOn")]
    pub based_on: String,
    /// Description of the WAF policy.
    #[serde(rename = "description")]
    pub description: String,
    /// Make this policy the default policy. The default policy is applied to
    /// every service not specifically assigned to another policy.
    #[serde(rename = "isDefault")]
    pub is_default: Option<bool>,
    /// The name of the WAF policy.
    #[serde(rename = "name")]
    pub name: String,
    /// Presets enabled on this policy. Unknown presets are ignored.
    #[serde(rename = "protectionPresets")]
    pub protection_presets:
        Option<Vec<crate::datadogV2::model::ApplicationSecurityPolicyProtectionPreset>>,
    /// Rule overrides applied by the policy.
    #[serde(rename = "rules")]
    pub rules: Option<Vec<crate::datadogV2::model::ApplicationSecurityPolicyRuleOverride>>,
    /// Deprecated: Ruleset overrides. Use `protectionPresets` instead.
    #[deprecated]
    #[serde(rename = "rulesets")]
    pub rulesets: Option<Vec<crate::datadogV2::model::ApplicationSecurityPolicyRulesetOverride>>,
    /// The scope of the WAF policy.
    #[serde(rename = "scope")]
    pub scope: Option<Vec<crate::datadogV2::model::ApplicationSecurityPolicyScope>>,
    /// Version of the WAF ruleset maintained by Datadog used by this policy. `0`, the default, uses the latest release. A negative value returns a `400` error.
    #[serde(rename = "version")]
    pub version: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityPolicyCreateAttributes {
    pub fn new(
        based_on: String,
        description: String,
        name: String,
    ) -> ApplicationSecurityPolicyCreateAttributes {
        #[allow(deprecated)]
        ApplicationSecurityPolicyCreateAttributes {
            based_on,
            description,
            is_default: None,
            name,
            protection_presets: None,
            rules: None,
            rulesets: None,
            scope: None,
            version: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn protection_presets(
        mut self,
        value: Vec<crate::datadogV2::model::ApplicationSecurityPolicyProtectionPreset>,
    ) -> Self {
        self.protection_presets = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn rules(
        mut self,
        value: Vec<crate::datadogV2::model::ApplicationSecurityPolicyRuleOverride>,
    ) -> Self {
        self.rules = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn rulesets(
        mut self,
        value: Vec<crate::datadogV2::model::ApplicationSecurityPolicyRulesetOverride>,
    ) -> Self {
        self.rulesets = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn scope(
        mut self,
        value: Vec<crate::datadogV2::model::ApplicationSecurityPolicyScope>,
    ) -> Self {
        self.scope = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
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

impl<'de> Deserialize<'de> for ApplicationSecurityPolicyCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityPolicyCreateAttributesVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityPolicyCreateAttributesVisitor {
            type Value = ApplicationSecurityPolicyCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut based_on: Option<String> = None;
                let mut description: Option<String> = None;
                let mut is_default: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut protection_presets: Option<
                    Vec<crate::datadogV2::model::ApplicationSecurityPolicyProtectionPreset>,
                > = None;
                let mut rules: Option<
                    Vec<crate::datadogV2::model::ApplicationSecurityPolicyRuleOverride>,
                > = None;
                let mut rulesets: Option<
                    Vec<crate::datadogV2::model::ApplicationSecurityPolicyRulesetOverride>,
                > = None;
                let mut scope: Option<
                    Vec<crate::datadogV2::model::ApplicationSecurityPolicyScope>,
                > = None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "basedOn" => {
                            based_on = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "isDefault" => {
                            if v.is_null() {
                                continue;
                            }
                            is_default = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "protectionPresets" => {
                            if v.is_null() {
                                continue;
                            }
                            protection_presets =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rules" => {
                            if v.is_null() {
                                continue;
                            }
                            rules = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rulesets" => {
                            if v.is_null() {
                                continue;
                            }
                            rulesets = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope" => {
                            if v.is_null() {
                                continue;
                            }
                            scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            if v.is_null() {
                                continue;
                            }
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let based_on = based_on.ok_or_else(|| M::Error::missing_field("based_on"))?;
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                #[allow(deprecated)]
                let content = ApplicationSecurityPolicyCreateAttributes {
                    based_on,
                    description,
                    is_default,
                    name,
                    protection_presets,
                    rules,
                    rulesets,
                    scope,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApplicationSecurityPolicyCreateAttributesVisitor)
    }
}
