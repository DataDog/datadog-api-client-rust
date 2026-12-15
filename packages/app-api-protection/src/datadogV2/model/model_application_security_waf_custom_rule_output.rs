// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// What the WAF custom rule produces when it matches, instead of an action. Cannot be combined with `action`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityWafCustomRuleOutput {
    /// Attributes added to the trace.
    #[serde(rename = "attributes")]
    pub attributes:
        Option<Vec<crate::datadogV2::model::ApplicationSecurityWafCustomRuleOutputAttribute>>,
    /// Indicates whether a security event is generated. Defaults to `true`.
    #[serde(rename = "event")]
    pub event: Option<bool>,
    /// Indicates whether the trace is kept. Defaults to `true`.
    #[serde(rename = "keep")]
    pub keep: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityWafCustomRuleOutput {
    pub fn new() -> ApplicationSecurityWafCustomRuleOutput {
        ApplicationSecurityWafCustomRuleOutput {
            attributes: None,
            event: None,
            keep: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn attributes(
        mut self,
        value: Vec<crate::datadogV2::model::ApplicationSecurityWafCustomRuleOutputAttribute>,
    ) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn event(mut self, value: bool) -> Self {
        self.event = Some(value);
        self
    }

    pub fn keep(mut self, value: bool) -> Self {
        self.keep = Some(value);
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

impl Default for ApplicationSecurityWafCustomRuleOutput {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ApplicationSecurityWafCustomRuleOutput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityWafCustomRuleOutputVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityWafCustomRuleOutputVisitor {
            type Value = ApplicationSecurityWafCustomRuleOutput;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attributes: Option<
                    Vec<crate::datadogV2::model::ApplicationSecurityWafCustomRuleOutputAttribute>,
                > = None;
                let mut event: Option<bool> = None;
                let mut keep: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "attributes" => {
                            if v.is_null() {
                                continue;
                            }
                            attributes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "event" => {
                            if v.is_null() {
                                continue;
                            }
                            event = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "keep" => {
                            if v.is_null() {
                                continue;
                            }
                            keep = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ApplicationSecurityWafCustomRuleOutput {
                    attributes,
                    event,
                    keep,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApplicationSecurityWafCustomRuleOutputVisitor)
    }
}
