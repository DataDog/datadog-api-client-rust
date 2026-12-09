// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Counts of non-deleted situational knowledge entries grouped by status.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeCountsByStatus {
    /// Number of disabled situational knowledge entries.
    #[serde(rename = "disabled")]
    pub disabled: i64,
    /// Number of enabled situational knowledge entries.
    #[serde(rename = "enabled")]
    pub enabled: i64,
    /// Number of AI-suggested entries pending approval.
    #[serde(rename = "pending_approval")]
    pub pending_approval: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeCountsByStatus {
    pub fn new(
        disabled: i64,
        enabled: i64,
        pending_approval: i64,
    ) -> SecurityAgentSituationalKnowledgeCountsByStatus {
        SecurityAgentSituationalKnowledgeCountsByStatus {
            disabled,
            enabled,
            pending_approval,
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeCountsByStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeCountsByStatusVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeCountsByStatusVisitor {
            type Value = SecurityAgentSituationalKnowledgeCountsByStatus;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut disabled: Option<i64> = None;
                let mut enabled: Option<i64> = None;
                let mut pending_approval: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "disabled" => {
                            disabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pending_approval" => {
                            pending_approval =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let disabled = disabled.ok_or_else(|| M::Error::missing_field("disabled"))?;
                let enabled = enabled.ok_or_else(|| M::Error::missing_field("enabled"))?;
                let pending_approval =
                    pending_approval.ok_or_else(|| M::Error::missing_field("pending_approval"))?;

                let content = SecurityAgentSituationalKnowledgeCountsByStatus {
                    disabled,
                    enabled,
                    pending_approval,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeCountsByStatusVisitor)
    }
}
