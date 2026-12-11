// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The parameters of an exclusion filter condition.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityWafExclusionFilterConditionParameters {
    /// The request inputs on which the condition is evaluated.
    #[serde(rename = "inputs")]
    pub inputs: Vec<crate::datadogV2::model::ApplicationSecurityWafExclusionFilterInput>,
    /// The values used by list operators such as `phrase_match`, `exact_match`, and `ip_match`.
    #[serde(rename = "list")]
    pub list: Option<Vec<String>>,
    /// Options for the operator of this condition.
    #[serde(rename = "options")]
    pub options: Option<crate::datadogV2::model::ApplicationSecurityWafCustomRuleConditionOptions>,
    /// The regular expression used by the `match_regex` and `!match_regex` operators.
    #[serde(rename = "regex")]
    pub regex: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityWafExclusionFilterConditionParameters {
    pub fn new(
        inputs: Vec<crate::datadogV2::model::ApplicationSecurityWafExclusionFilterInput>,
    ) -> ApplicationSecurityWafExclusionFilterConditionParameters {
        ApplicationSecurityWafExclusionFilterConditionParameters {
            inputs,
            list: None,
            options: None,
            regex: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn list(mut self, value: Vec<String>) -> Self {
        self.list = Some(value);
        self
    }

    pub fn options(
        mut self,
        value: crate::datadogV2::model::ApplicationSecurityWafCustomRuleConditionOptions,
    ) -> Self {
        self.options = Some(value);
        self
    }

    pub fn regex(mut self, value: String) -> Self {
        self.regex = Some(value);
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

impl<'de> Deserialize<'de> for ApplicationSecurityWafExclusionFilterConditionParameters {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityWafExclusionFilterConditionParametersVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityWafExclusionFilterConditionParametersVisitor {
            type Value = ApplicationSecurityWafExclusionFilterConditionParameters;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut inputs: Option<
                    Vec<crate::datadogV2::model::ApplicationSecurityWafExclusionFilterInput>,
                > = None;
                let mut list: Option<Vec<String>> = None;
                let mut options: Option<
                    crate::datadogV2::model::ApplicationSecurityWafCustomRuleConditionOptions,
                > = None;
                let mut regex: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "inputs" => {
                            inputs = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "list" => {
                            if v.is_null() {
                                continue;
                            }
                            list = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "options" => {
                            if v.is_null() {
                                continue;
                            }
                            options = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "regex" => {
                            if v.is_null() {
                                continue;
                            }
                            regex = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let inputs = inputs.ok_or_else(|| M::Error::missing_field("inputs"))?;

                let content = ApplicationSecurityWafExclusionFilterConditionParameters {
                    inputs,
                    list,
                    options,
                    regex,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(ApplicationSecurityWafExclusionFilterConditionParametersVisitor)
    }
}
