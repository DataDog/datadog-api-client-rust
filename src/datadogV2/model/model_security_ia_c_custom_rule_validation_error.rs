// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// An error that the Rego compiler or the scanner reports.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleValidationError {
    /// The error code, for example `rego_parse_error`, `rego_runtime_error`, or `scanner_timeout` when the scanner doesn't finish within 30 seconds.
    #[serde(rename = "code")]
    pub code: String,
    /// The column where the error ends, starting at `1`. `0` when the position is unknown.
    #[serde(rename = "end_column")]
    pub end_column: i64,
    /// The line where the error ends, starting at `1`. `0` when the position is unknown.
    #[serde(rename = "end_line")]
    pub end_line: i64,
    /// The error message.
    #[serde(rename = "message")]
    pub message: String,
    /// The column where the error starts, starting at `1`. `0` when the position is unknown.
    #[serde(rename = "start_column")]
    pub start_column: i64,
    /// The line where the error starts, starting at `1`. `0` when the position is unknown.
    #[serde(rename = "start_line")]
    pub start_line: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleValidationError {
    pub fn new(
        code: String,
        end_column: i64,
        end_line: i64,
        message: String,
        start_column: i64,
        start_line: i64,
    ) -> SecurityIaCCustomRuleValidationError {
        SecurityIaCCustomRuleValidationError {
            code,
            end_column,
            end_line,
            message,
            start_column,
            start_line,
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleValidationError {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleValidationErrorVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleValidationErrorVisitor {
            type Value = SecurityIaCCustomRuleValidationError;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut code: Option<String> = None;
                let mut end_column: Option<i64> = None;
                let mut end_line: Option<i64> = None;
                let mut message: Option<String> = None;
                let mut start_column: Option<i64> = None;
                let mut start_line: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "code" => {
                            code = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "end_column" => {
                            end_column = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "end_line" => {
                            end_line = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "message" => {
                            message = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "start_column" => {
                            start_column =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "start_line" => {
                            start_line = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let code = code.ok_or_else(|| M::Error::missing_field("code"))?;
                let end_column = end_column.ok_or_else(|| M::Error::missing_field("end_column"))?;
                let end_line = end_line.ok_or_else(|| M::Error::missing_field("end_line"))?;
                let message = message.ok_or_else(|| M::Error::missing_field("message"))?;
                let start_column =
                    start_column.ok_or_else(|| M::Error::missing_field("start_column"))?;
                let start_line = start_line.ok_or_else(|| M::Error::missing_field("start_line"))?;

                let content = SecurityIaCCustomRuleValidationError {
                    code,
                    end_column,
                    end_line,
                    message,
                    start_column,
                    start_line,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityIaCCustomRuleValidationErrorVisitor)
    }
}
