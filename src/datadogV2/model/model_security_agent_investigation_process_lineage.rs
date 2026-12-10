// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A process tree around the processes that an alert was raised on.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentInvestigationProcessLineage {
    /// The processes that the alert was raised on.
    #[serde(rename = "entities")]
    pub entities: Option<Vec<crate::datadogV2::model::SecurityAgentInvestigationStepEntity>>,
    /// The processes in the tree.
    #[serde(rename = "processes")]
    pub processes: Vec<crate::datadogV2::model::SecurityAgentInvestigationLineageProcess>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentInvestigationProcessLineage {
    pub fn new(
        processes: Vec<crate::datadogV2::model::SecurityAgentInvestigationLineageProcess>,
    ) -> SecurityAgentInvestigationProcessLineage {
        SecurityAgentInvestigationProcessLineage {
            entities: None,
            processes,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn entities(
        mut self,
        value: Vec<crate::datadogV2::model::SecurityAgentInvestigationStepEntity>,
    ) -> Self {
        self.entities = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentInvestigationProcessLineage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentInvestigationProcessLineageVisitor;
        impl<'a> Visitor<'a> for SecurityAgentInvestigationProcessLineageVisitor {
            type Value = SecurityAgentInvestigationProcessLineage;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut entities: Option<
                    Vec<crate::datadogV2::model::SecurityAgentInvestigationStepEntity>,
                > = None;
                let mut processes: Option<
                    Vec<crate::datadogV2::model::SecurityAgentInvestigationLineageProcess>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "entities" => {
                            if v.is_null() {
                                continue;
                            }
                            entities = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "processes" => {
                            processes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let processes = processes.ok_or_else(|| M::Error::missing_field("processes"))?;

                let content = SecurityAgentInvestigationProcessLineage {
                    entities,
                    processes,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentInvestigationProcessLineageVisitor)
    }
}
