// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Read-only provenance information for a learned situational knowledge entry, or `null` for manually authored entries.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentKnowledgeProvenance {
    /// Human-readable key or label of the originating case, if applicable.
    #[serde(
        rename = "case_key",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub case_key: Option<Option<String>>,
    /// Relative Datadog URL path to the originating case, if applicable.
    #[serde(
        rename = "case_path",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub case_path: Option<Option<String>>,
    /// Identifier of the learning run or source item, if available.
    #[serde(
        rename = "source_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub source_id: Option<Option<String>>,
    /// Origin of the learned entry. Always `analyst_learning`.
    #[serde(rename = "source_type")]
    pub source_type: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentKnowledgeProvenance {
    pub fn new(source_type: String) -> SecurityAgentKnowledgeProvenance {
        SecurityAgentKnowledgeProvenance {
            case_key: None,
            case_path: None,
            source_id: None,
            source_type,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn case_key(mut self, value: Option<String>) -> Self {
        self.case_key = Some(value);
        self
    }

    pub fn case_path(mut self, value: Option<String>) -> Self {
        self.case_path = Some(value);
        self
    }

    pub fn source_id(mut self, value: Option<String>) -> Self {
        self.source_id = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentKnowledgeProvenance {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentKnowledgeProvenanceVisitor;
        impl<'a> Visitor<'a> for SecurityAgentKnowledgeProvenanceVisitor {
            type Value = SecurityAgentKnowledgeProvenance;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut case_key: Option<Option<String>> = None;
                let mut case_path: Option<Option<String>> = None;
                let mut source_id: Option<Option<String>> = None;
                let mut source_type: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "case_key" => {
                            case_key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "case_path" => {
                            case_path = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_id" => {
                            source_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_type" => {
                            source_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let source_type =
                    source_type.ok_or_else(|| M::Error::missing_field("source_type"))?;

                let content = SecurityAgentKnowledgeProvenance {
                    case_key,
                    case_path,
                    source_id,
                    source_type,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentKnowledgeProvenanceVisitor)
    }
}
