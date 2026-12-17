// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A condition matched by an API data scanner.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityDataScannerCondition {
    /// The operator used to match the parameter name (`key`) or value (`value`) of an API request or response.
    /// - `match_regex`: matches when the regular expression in `parameters.regex` matches.
    /// - `match_regex_with_checksum`: matches when the regular expression in `parameters.regex` matches
    ///   and the match also passes a checksum validation.
    /// - `phrase_match`: matches when one of the phrases in `parameters.list` is found.
    /// - `exact_match`: matches when the scanned string is exactly one of the strings in `parameters.list`.
    #[serde(rename = "operator")]
    pub operator: crate::datadogV2::model::ApplicationSecurityDataScannerConditionOperator,
    /// The parameters of an API data scanner condition. `regex` is required by the `match_regex`
    /// and `match_regex_with_checksum` operators, and `list` by the `phrase_match` and `exact_match` operators.
    #[serde(rename = "parameters")]
    pub parameters: crate::datadogV2::model::ApplicationSecurityDataScannerConditionParameters,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityDataScannerCondition {
    pub fn new(
        operator: crate::datadogV2::model::ApplicationSecurityDataScannerConditionOperator,
        parameters: crate::datadogV2::model::ApplicationSecurityDataScannerConditionParameters,
    ) -> ApplicationSecurityDataScannerCondition {
        ApplicationSecurityDataScannerCondition {
            operator,
            parameters,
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

impl<'de> Deserialize<'de> for ApplicationSecurityDataScannerCondition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityDataScannerConditionVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityDataScannerConditionVisitor {
            type Value = ApplicationSecurityDataScannerCondition;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut operator: Option<
                    crate::datadogV2::model::ApplicationSecurityDataScannerConditionOperator,
                > = None;
                let mut parameters: Option<
                    crate::datadogV2::model::ApplicationSecurityDataScannerConditionParameters,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "operator" => {
                            operator = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _operator) = operator {
                                match _operator {
                                    crate::datadogV2::model::ApplicationSecurityDataScannerConditionOperator::UnparsedObject(_operator) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "parameters" => {
                            parameters = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let operator = operator.ok_or_else(|| M::Error::missing_field("operator"))?;
                let parameters = parameters.ok_or_else(|| M::Error::missing_field("parameters"))?;

                let content = ApplicationSecurityDataScannerCondition {
                    operator,
                    parameters,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApplicationSecurityDataScannerConditionVisitor)
    }
}
