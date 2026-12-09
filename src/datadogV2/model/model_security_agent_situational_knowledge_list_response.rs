// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Paginated list of situational knowledge entries.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeListResponse {
    /// Situational knowledge entries for the requested page.
    #[serde(rename = "data")]
    pub data: Vec<crate::datadogV2::model::SecurityAgentSituationalKnowledgeData>,
    /// Response metadata for listing situational knowledge entries.
    #[serde(rename = "meta")]
    pub meta: crate::datadogV2::model::SecurityAgentSituationalKnowledgeListMeta,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeListResponse {
    pub fn new(
        data: Vec<crate::datadogV2::model::SecurityAgentSituationalKnowledgeData>,
        meta: crate::datadogV2::model::SecurityAgentSituationalKnowledgeListMeta,
    ) -> SecurityAgentSituationalKnowledgeListResponse {
        SecurityAgentSituationalKnowledgeListResponse {
            data,
            meta,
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeListResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeListResponseVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeListResponseVisitor {
            type Value = SecurityAgentSituationalKnowledgeListResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data: Option<
                    Vec<crate::datadogV2::model::SecurityAgentSituationalKnowledgeData>,
                > = None;
                let mut meta: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeListMeta,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data" => {
                            data = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "meta" => {
                            meta = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let data = data.ok_or_else(|| M::Error::missing_field("data"))?;
                let meta = meta.ok_or_else(|| M::Error::missing_field("meta"))?;

                let content = SecurityAgentSituationalKnowledgeListResponse {
                    data,
                    meta,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeListResponseVisitor)
    }
}
