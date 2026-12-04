// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The outcome of the validation.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleValidationResultAttributes {
    /// The compilation and runtime errors, ordered by position. Empty when the rule is valid.
    #[serde(rename = "errors")]
    pub errors: Vec<crate::datadogV2::model::SecurityIaCCustomRuleValidationError>,
    /// The resources of `sample_file` that the rule detects. Empty when the request has no `sample_file`, or when the rule matches nothing.
    #[serde(rename = "findings")]
    pub findings: Vec<crate::datadogV2::model::SecurityIaCCustomRuleValidationFinding>,
    /// `true` when the rule compiles, and runs on `sample_file` without errors when the request has one.
    /// `false` when `errors` isn't empty.
    #[serde(rename = "is_valid")]
    pub is_valid: bool,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleValidationResultAttributes {
    pub fn new(
        errors: Vec<crate::datadogV2::model::SecurityIaCCustomRuleValidationError>,
        findings: Vec<crate::datadogV2::model::SecurityIaCCustomRuleValidationFinding>,
        is_valid: bool,
    ) -> SecurityIaCCustomRuleValidationResultAttributes {
        SecurityIaCCustomRuleValidationResultAttributes {
            errors,
            findings,
            is_valid,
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleValidationResultAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleValidationResultAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleValidationResultAttributesVisitor {
            type Value = SecurityIaCCustomRuleValidationResultAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut errors: Option<
                    Vec<crate::datadogV2::model::SecurityIaCCustomRuleValidationError>,
                > = None;
                let mut findings: Option<
                    Vec<crate::datadogV2::model::SecurityIaCCustomRuleValidationFinding>,
                > = None;
                let mut is_valid: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "errors" => {
                            errors = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "findings" => {
                            findings = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_valid" => {
                            is_valid = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let errors = errors.ok_or_else(|| M::Error::missing_field("errors"))?;
                let findings = findings.ok_or_else(|| M::Error::missing_field("findings"))?;
                let is_valid = is_valid.ok_or_else(|| M::Error::missing_field("is_valid"))?;

                let content = SecurityIaCCustomRuleValidationResultAttributes {
                    errors,
                    findings,
                    is_valid,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityIaCCustomRuleValidationResultAttributesVisitor)
    }
}
