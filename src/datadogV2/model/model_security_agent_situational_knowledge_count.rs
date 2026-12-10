// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The number of entries in one group. Only the grouped-by fields are set.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeCount {
    /// The UUID of the user who saved the entries, when grouping by `author_uuid`.
    #[serde(rename = "author_uuid")]
    pub author_uuid: Option<String>,
    /// The number of entries in the group.
    #[serde(rename = "count")]
    pub count: i64,
    /// Whether the entries are expired, when grouping by `expired`.
    #[serde(rename = "expired")]
    pub expired: Option<bool>,
    /// The status of an entry. Bits Security Analyst reads `enabled` entries only. `pending_approval` marks an entry
    /// Bits Security Analyst suggested, which waits for review. `deleted` is only returned by the delete endpoint.
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeCount {
    pub fn new(count: i64) -> SecurityAgentSituationalKnowledgeCount {
        SecurityAgentSituationalKnowledgeCount {
            author_uuid: None,
            count,
            expired: None,
            status: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn author_uuid(mut self, value: String) -> Self {
        self.author_uuid = Some(value);
        self
    }

    pub fn expired(mut self, value: bool) -> Self {
        self.expired = Some(value);
        self
    }

    pub fn status(
        mut self,
        value: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
    ) -> Self {
        self.status = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeCount {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeCountVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeCountVisitor {
            type Value = SecurityAgentSituationalKnowledgeCount;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut author_uuid: Option<String> = None;
                let mut count: Option<i64> = None;
                let mut expired: Option<bool> = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "author_uuid" => {
                            if v.is_null() {
                                continue;
                            }
                            author_uuid =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "count" => {
                            count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expired" => {
                            if v.is_null() {
                                continue;
                            }
                            expired = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus::UnparsedObject(_status) => {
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
                let count = count.ok_or_else(|| M::Error::missing_field("count"))?;

                let content = SecurityAgentSituationalKnowledgeCount {
                    author_uuid,
                    count,
                    expired,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeCountVisitor)
    }
}
