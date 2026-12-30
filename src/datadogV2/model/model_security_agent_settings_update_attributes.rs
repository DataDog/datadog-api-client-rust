// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The settings to change. At least one is required.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSettingsUpdateAttributes {
    /// The lowest signal severity that Bits Security Analyst investigates automatically. It is `medium` until the
    /// organization changes it, and goes back to `medium` when Bits Security Analyst is turned off. It does not turn
    /// on any detection rule: a lower severity adds investigations only for rules that Bits Security Analyst is
    /// already turned on for. The query filter and the supported sources still apply. It does not apply to
    /// investigations started by a person or through the API.
    #[serde(rename = "minimum_severity")]
    pub minimum_severity: Option<crate::datadogV2::model::SecurityAgentMinimumSeverity>,
    /// The query that a signal must match for Bits Security Analyst to investigate it automatically. It uses the
    /// signal search syntax, without the full-text search on all attributes (`*:`). Values are case-sensitive, and
    /// operators such as `AND` and `OR` must be uppercase. An empty string means no filter: send one to remove the
    /// filter. A query that is not valid, or `null`, gets a `400` and changes nothing. A valid query that matches no
    /// signal stops all automatic investigations. A signal that matches must still come from an enabled detection
    /// rule and a supported source, and reach the minimum severity. The filter is removed when Bits Security Analyst
    /// is turned off. It does not apply to investigations that a person or an API call starts on a specific signal.
    /// It does apply when you catch up on signals that were skipped because of a usage limit.
    #[serde(rename = "query_filter")]
    pub query_filter: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSettingsUpdateAttributes {
    pub fn new() -> SecurityAgentSettingsUpdateAttributes {
        SecurityAgentSettingsUpdateAttributes {
            minimum_severity: None,
            query_filter: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn minimum_severity(
        mut self,
        value: crate::datadogV2::model::SecurityAgentMinimumSeverity,
    ) -> Self {
        self.minimum_severity = Some(value);
        self
    }

    pub fn query_filter(mut self, value: String) -> Self {
        self.query_filter = Some(value);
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

impl Default for SecurityAgentSettingsUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for SecurityAgentSettingsUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSettingsUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSettingsUpdateAttributesVisitor {
            type Value = SecurityAgentSettingsUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut minimum_severity: Option<
                    crate::datadogV2::model::SecurityAgentMinimumSeverity,
                > = None;
                let mut query_filter: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "minimum_severity" => {
                            if v.is_null() {
                                continue;
                            }
                            minimum_severity =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _minimum_severity) = minimum_severity {
                                match _minimum_severity {
                                    crate::datadogV2::model::SecurityAgentMinimumSeverity::UnparsedObject(_minimum_severity) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "query_filter" => {
                            if v.is_null() {
                                continue;
                            }
                            query_filter =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = SecurityAgentSettingsUpdateAttributes {
                    minimum_severity,
                    query_filter,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSettingsUpdateAttributesVisitor)
    }
}
