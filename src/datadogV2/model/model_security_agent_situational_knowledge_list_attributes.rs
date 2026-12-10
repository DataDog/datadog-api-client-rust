// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a page of situational knowledge entries.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeListAttributes {
    /// The entries of the page.
    #[serde(rename = "entries")]
    pub entries: Vec<crate::datadogV2::model::SecurityAgentSituationalKnowledgeEntry>,
    /// The maximum length of an entry's `content`, in bytes.
    #[serde(rename = "max_contents_length")]
    pub max_contents_length: i64,
    /// The maximum length of an entry's `title`, in bytes.
    #[serde(rename = "max_title_length")]
    pub max_title_length: i64,
    /// The organization ID.
    #[serde(rename = "org_id")]
    pub org_id: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeListAttributes {
    pub fn new(
        entries: Vec<crate::datadogV2::model::SecurityAgentSituationalKnowledgeEntry>,
        max_contents_length: i64,
        max_title_length: i64,
        org_id: i64,
    ) -> SecurityAgentSituationalKnowledgeListAttributes {
        SecurityAgentSituationalKnowledgeListAttributes {
            entries,
            max_contents_length,
            max_title_length,
            org_id,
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeListAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeListAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeListAttributesVisitor {
            type Value = SecurityAgentSituationalKnowledgeListAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut entries: Option<
                    Vec<crate::datadogV2::model::SecurityAgentSituationalKnowledgeEntry>,
                > = None;
                let mut max_contents_length: Option<i64> = None;
                let mut max_title_length: Option<i64> = None;
                let mut org_id: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "entries" => {
                            entries = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_contents_length" => {
                            max_contents_length =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_title_length" => {
                            max_title_length =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "org_id" => {
                            org_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let entries = entries.ok_or_else(|| M::Error::missing_field("entries"))?;
                let max_contents_length = max_contents_length
                    .ok_or_else(|| M::Error::missing_field("max_contents_length"))?;
                let max_title_length =
                    max_title_length.ok_or_else(|| M::Error::missing_field("max_title_length"))?;
                let org_id = org_id.ok_or_else(|| M::Error::missing_field("org_id"))?;

                let content = SecurityAgentSituationalKnowledgeListAttributes {
                    entries,
                    max_contents_length,
                    max_title_length,
                    org_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeListAttributesVisitor)
    }
}
