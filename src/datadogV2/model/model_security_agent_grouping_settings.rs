// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Signal grouping configuration for Bits Security Analyst investigations.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentGroupingSettings {
    /// Ordered list of selected Cloud SIEM signal grouping strategies (at most 1).
    #[serde(rename = "strategies")]
    pub strategies: Vec<crate::datadogV2::model::SecurityAgentGroupingStrategy>,
    /// Schema version for grouping settings.
    #[serde(rename = "version")]
    pub version: crate::datadogV2::model::SecurityAgentGroupingSettingsVersion,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentGroupingSettings {
    pub fn new(
        strategies: Vec<crate::datadogV2::model::SecurityAgentGroupingStrategy>,
        version: crate::datadogV2::model::SecurityAgentGroupingSettingsVersion,
    ) -> SecurityAgentGroupingSettings {
        SecurityAgentGroupingSettings {
            strategies,
            version,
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

impl<'de> Deserialize<'de> for SecurityAgentGroupingSettings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentGroupingSettingsVisitor;
        impl<'a> Visitor<'a> for SecurityAgentGroupingSettingsVisitor {
            type Value = SecurityAgentGroupingSettings;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut strategies: Option<
                    Vec<crate::datadogV2::model::SecurityAgentGroupingStrategy>,
                > = None;
                let mut version: Option<
                    crate::datadogV2::model::SecurityAgentGroupingSettingsVersion,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "strategies" => {
                            strategies = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _version) = version {
                                match _version {
                                    crate::datadogV2::model::SecurityAgentGroupingSettingsVersion::UnparsedObject(_version) => {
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
                let strategies = strategies.ok_or_else(|| M::Error::missing_field("strategies"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityAgentGroupingSettings {
                    strategies,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentGroupingSettingsVisitor)
    }
}
