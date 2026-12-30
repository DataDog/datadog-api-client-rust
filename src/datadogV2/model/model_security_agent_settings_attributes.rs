// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The Bits Security Analyst settings of the organization.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSettingsAttributes {
    /// The lowest signal severity that Bits Security Analyst investigates automatically. It is `medium` until the
    /// organization changes it, and goes back to `medium` when Bits Security Analyst is turned off. It does not turn
    /// on any detection rule: a lower severity adds investigations only for rules that Bits Security Analyst is
    /// already turned on for. The query filter and the supported sources still apply. It does not apply to
    /// investigations started by a person or through the API.
    #[serde(rename = "minimum_severity")]
    pub minimum_severity: crate::datadogV2::model::SecurityAgentMinimumSeverity,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSettingsAttributes {
    pub fn new(
        minimum_severity: crate::datadogV2::model::SecurityAgentMinimumSeverity,
    ) -> SecurityAgentSettingsAttributes {
        SecurityAgentSettingsAttributes {
            minimum_severity,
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

impl<'de> Deserialize<'de> for SecurityAgentSettingsAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSettingsAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSettingsAttributesVisitor {
            type Value = SecurityAgentSettingsAttributes;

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
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "minimum_severity" => {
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let minimum_severity =
                    minimum_severity.ok_or_else(|| M::Error::missing_field("minimum_severity"))?;

                let content = SecurityAgentSettingsAttributes {
                    minimum_severity,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSettingsAttributesVisitor)
    }
}
