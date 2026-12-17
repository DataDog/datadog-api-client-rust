// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The parameters of an API data scanner condition. `regex` is required by the `match_regex`
/// and `match_regex_with_checksum` operators, and `list` by the `phrase_match` and `exact_match` operators.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityDataScannerConditionParameters {
    /// The strings used by the `phrase_match` and `exact_match` operators.
    #[serde(rename = "list")]
    pub list: Option<Vec<String>>,
    /// Options of an API data scanner condition.
    #[serde(rename = "options")]
    pub options: Option<crate::datadogV2::model::ApplicationSecurityDataScannerConditionOptions>,
    /// The regular expression used by the `match_regex` and `match_regex_with_checksum` operators.
    #[serde(rename = "regex")]
    pub regex: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityDataScannerConditionParameters {
    pub fn new() -> ApplicationSecurityDataScannerConditionParameters {
        ApplicationSecurityDataScannerConditionParameters {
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
        value: crate::datadogV2::model::ApplicationSecurityDataScannerConditionOptions,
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

impl Default for ApplicationSecurityDataScannerConditionParameters {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ApplicationSecurityDataScannerConditionParameters {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityDataScannerConditionParametersVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityDataScannerConditionParametersVisitor {
            type Value = ApplicationSecurityDataScannerConditionParameters;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut list: Option<Vec<String>> = None;
                let mut options: Option<
                    crate::datadogV2::model::ApplicationSecurityDataScannerConditionOptions,
                > = None;
                let mut regex: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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

                let content = ApplicationSecurityDataScannerConditionParameters {
                    list,
                    options,
                    regex,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApplicationSecurityDataScannerConditionParametersVisitor)
    }
}
