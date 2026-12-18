// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Additional model names that a `custom_model` rule applies to. Set exactly one key:
/// `equals`, `starts_with`, `ends_with`, or `contains` with a non-empty string, or `or`
/// with a flat list of those conditions. Regular expressions, `and`, and nested `or`
/// are not supported. The compact JSON must be at most 1 KiB.
/// Only allowed on `custom_model` rules.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsCustomPricingModelMatch {
    /// Matches model names that contain this string.
    #[serde(rename = "contains")]
    pub contains: Option<String>,
    /// Matches model names that end with this string.
    #[serde(rename = "ends_with")]
    pub ends_with: Option<String>,
    /// Matches model names equal to this string.
    #[serde(rename = "equals")]
    pub equals: Option<String>,
    /// A list of model name conditions, any one of which matches.
    #[serde(rename = "or")]
    pub or: Option<Vec<crate::datadogV2::model::LLMObsCustomPricingModelMatchClause>>,
    /// Matches model names that start with this string.
    #[serde(rename = "starts_with")]
    pub starts_with: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsCustomPricingModelMatch {
    pub fn new() -> LLMObsCustomPricingModelMatch {
        LLMObsCustomPricingModelMatch {
            contains: None,
            ends_with: None,
            equals: None,
            or: None,
            starts_with: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn contains(mut self, value: String) -> Self {
        self.contains = Some(value);
        self
    }

    pub fn ends_with(mut self, value: String) -> Self {
        self.ends_with = Some(value);
        self
    }

    pub fn equals(mut self, value: String) -> Self {
        self.equals = Some(value);
        self
    }

    pub fn or(
        mut self,
        value: Vec<crate::datadogV2::model::LLMObsCustomPricingModelMatchClause>,
    ) -> Self {
        self.or = Some(value);
        self
    }

    pub fn starts_with(mut self, value: String) -> Self {
        self.starts_with = Some(value);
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

impl Default for LLMObsCustomPricingModelMatch {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for LLMObsCustomPricingModelMatch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsCustomPricingModelMatchVisitor;
        impl<'a> Visitor<'a> for LLMObsCustomPricingModelMatchVisitor {
            type Value = LLMObsCustomPricingModelMatch;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut contains: Option<String> = None;
                let mut ends_with: Option<String> = None;
                let mut equals: Option<String> = None;
                let mut or: Option<
                    Vec<crate::datadogV2::model::LLMObsCustomPricingModelMatchClause>,
                > = None;
                let mut starts_with: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "contains" => {
                            if v.is_null() {
                                continue;
                            }
                            contains = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ends_with" => {
                            if v.is_null() {
                                continue;
                            }
                            ends_with = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "equals" => {
                            if v.is_null() {
                                continue;
                            }
                            equals = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "or" => {
                            if v.is_null() {
                                continue;
                            }
                            or = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "starts_with" => {
                            if v.is_null() {
                                continue;
                            }
                            starts_with =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = LLMObsCustomPricingModelMatch {
                    contains,
                    ends_with,
                    equals,
                    or,
                    starts_with,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsCustomPricingModelMatchVisitor)
    }
}
