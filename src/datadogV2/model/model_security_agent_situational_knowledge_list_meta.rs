// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Response metadata for listing situational knowledge entries.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeListMeta {
    /// Counts of non-deleted situational knowledge entries grouped by status.
    #[serde(rename = "counts_by_status")]
    pub counts_by_status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeCountsByStatus,
    /// Pagination metadata for situational knowledge listing.
    #[serde(rename = "page")]
    pub page: crate::datadogV2::model::SecurityAgentSituationalKnowledgeListMetaPage,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeListMeta {
    pub fn new(
        counts_by_status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeCountsByStatus,
        page: crate::datadogV2::model::SecurityAgentSituationalKnowledgeListMetaPage,
    ) -> SecurityAgentSituationalKnowledgeListMeta {
        SecurityAgentSituationalKnowledgeListMeta {
            counts_by_status,
            page,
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeListMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeListMetaVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeListMetaVisitor {
            type Value = SecurityAgentSituationalKnowledgeListMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut counts_by_status: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeCountsByStatus,
                > = None;
                let mut page: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeListMetaPage,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "counts_by_status" => {
                            counts_by_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "page" => {
                            page = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let counts_by_status =
                    counts_by_status.ok_or_else(|| M::Error::missing_field("counts_by_status"))?;
                let page = page.ok_or_else(|| M::Error::missing_field("page"))?;

                let content = SecurityAgentSituationalKnowledgeListMeta {
                    counts_by_status,
                    page,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeListMetaVisitor)
    }
}
