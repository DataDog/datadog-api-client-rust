// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Read-only. Where an entry Bits Security Analyst learned came from. `null` for entries saved by users and when
/// the source cannot be resolved.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeSource {
    /// The name of the source item.
    #[serialize_always]
    #[serde(rename = "label")]
    pub label: Option<String>,
    /// When the source item was closed.
    #[serialize_always]
    #[serde(rename = "observed_at")]
    pub observed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The platform the entry was learned from. New values can appear without notice.
    #[serde(rename = "platform_type")]
    pub platform_type: String,
    /// A relative link to the source item in Datadog.
    #[serialize_always]
    #[serde(rename = "url")]
    pub url: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeSource {
    pub fn new(
        label: Option<String>,
        observed_at: Option<chrono::DateTime<chrono::Utc>>,
        platform_type: String,
        url: Option<String>,
    ) -> SecurityAgentSituationalKnowledgeSource {
        SecurityAgentSituationalKnowledgeSource {
            label,
            observed_at,
            platform_type,
            url,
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeSourceVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeSourceVisitor {
            type Value = SecurityAgentSituationalKnowledgeSource;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut label: Option<Option<String>> = None;
                let mut observed_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut platform_type: Option<String> = None;
                let mut url: Option<Option<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "label" => {
                            label = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "observed_at" => {
                            observed_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "platform_type" => {
                            platform_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "url" => {
                            url = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let label = label.ok_or_else(|| M::Error::missing_field("label"))?;
                let observed_at =
                    observed_at.ok_or_else(|| M::Error::missing_field("observed_at"))?;
                let platform_type =
                    platform_type.ok_or_else(|| M::Error::missing_field("platform_type"))?;
                let url = url.ok_or_else(|| M::Error::missing_field("url"))?;

                let content = SecurityAgentSituationalKnowledgeSource {
                    label,
                    observed_at,
                    platform_type,
                    url,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeSourceVisitor)
    }
}
