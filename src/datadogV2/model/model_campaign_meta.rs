// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Counts for the campaign, returned with `include_meta=true`. Counts can lag a few minutes behind a change to the campaign or its rules.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CampaignMeta {
    /// The number of entities in the campaign.
    #[serde(rename = "entity_count")]
    pub entity_count: Option<i64>,
    /// The number of rules in the campaign.
    #[serde(rename = "rule_count")]
    pub rule_count: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CampaignMeta {
    pub fn new() -> CampaignMeta {
        CampaignMeta {
            entity_count: None,
            rule_count: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn entity_count(mut self, value: i64) -> Self {
        self.entity_count = Some(value);
        self
    }

    pub fn rule_count(mut self, value: i64) -> Self {
        self.rule_count = Some(value);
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

impl Default for CampaignMeta {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for CampaignMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CampaignMetaVisitor;
        impl<'a> Visitor<'a> for CampaignMetaVisitor {
            type Value = CampaignMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut entity_count: Option<i64> = None;
                let mut rule_count: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "entity_count" => {
                            if v.is_null() {
                                continue;
                            }
                            entity_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_count" => {
                            if v.is_null() {
                                continue;
                            }
                            rule_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = CampaignMeta {
                    entity_count,
                    rule_count,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CampaignMetaVisitor)
    }
}
