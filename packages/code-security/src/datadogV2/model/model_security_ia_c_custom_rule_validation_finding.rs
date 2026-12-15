// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A resource of the sample file that the rule detects.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityIaCCustomRuleValidationFinding {
    /// The last line of the finding in `sample_file`, starting at `1`.
    #[serde(rename = "end_line")]
    pub end_line: i64,
    /// The name of the detected resource, as the rule reports it.
    #[serde(rename = "resource_name")]
    pub resource_name: String,
    /// The type of the detected resource, as the rule reports it.
    #[serde(rename = "resource_type")]
    pub resource_type: String,
    /// The search key that the rule reports, which locates the detected value in `sample_file`.
    #[serde(rename = "search_key")]
    pub search_key: String,
    /// The first line of the finding in `sample_file`, starting at `1`.
    #[serde(rename = "start_line")]
    pub start_line: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityIaCCustomRuleValidationFinding {
    pub fn new(
        end_line: i64,
        resource_name: String,
        resource_type: String,
        search_key: String,
        start_line: i64,
    ) -> SecurityIaCCustomRuleValidationFinding {
        SecurityIaCCustomRuleValidationFinding {
            end_line,
            resource_name,
            resource_type,
            search_key,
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleValidationFinding {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityIaCCustomRuleValidationFindingVisitor;
        impl<'a> Visitor<'a> for SecurityIaCCustomRuleValidationFindingVisitor {
            type Value = SecurityIaCCustomRuleValidationFinding;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut end_line: Option<i64> = None;
                let mut resource_name: Option<String> = None;
                let mut resource_type: Option<String> = None;
                let mut search_key: Option<String> = None;
                let mut start_line: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "end_line" => {
                            end_line = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_name" => {
                            resource_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_type" => {
                            resource_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "search_key" => {
                            search_key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let end_line = end_line.ok_or_else(|| M::Error::missing_field("end_line"))?;
                let resource_name =
                    resource_name.ok_or_else(|| M::Error::missing_field("resource_name"))?;
                let resource_type =
                    resource_type.ok_or_else(|| M::Error::missing_field("resource_type"))?;
                let search_key = search_key.ok_or_else(|| M::Error::missing_field("search_key"))?;
                let start_line = start_line.ok_or_else(|| M::Error::missing_field("start_line"))?;

                let content = SecurityIaCCustomRuleValidationFinding {
                    end_line,
                    resource_name,
                    resource_type,
                    search_key,
                    start_line,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityIaCCustomRuleValidationFindingVisitor)
    }
}
