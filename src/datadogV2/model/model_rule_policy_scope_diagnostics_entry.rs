// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The parts of the scope of one entity kind that the policy scope cannot express.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RulePolicyScopeDiagnosticsEntry {
    /// Query terms that the policy scope drops.
    #[serde(rename = "dropped_fields")]
    pub dropped_fields: Vec<crate::datadogV2::model::RulePolicyScopeDiagnosticsTerm>,
    /// The entity kind.
    #[serde(rename = "kind")]
    pub kind: String,
    /// Query terms that the policy scope cannot model, such as comparisons or ranges.
    #[serde(rename = "unsupported_nodes")]
    pub unsupported_nodes: Option<Vec<crate::datadogV2::model::RulePolicyScopeDiagnosticsTerm>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RulePolicyScopeDiagnosticsEntry {
    pub fn new(
        dropped_fields: Vec<crate::datadogV2::model::RulePolicyScopeDiagnosticsTerm>,
        kind: String,
    ) -> RulePolicyScopeDiagnosticsEntry {
        RulePolicyScopeDiagnosticsEntry {
            dropped_fields,
            kind,
            unsupported_nodes: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn unsupported_nodes(
        mut self,
        value: Vec<crate::datadogV2::model::RulePolicyScopeDiagnosticsTerm>,
    ) -> Self {
        self.unsupported_nodes = Some(value);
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

impl<'de> Deserialize<'de> for RulePolicyScopeDiagnosticsEntry {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RulePolicyScopeDiagnosticsEntryVisitor;
        impl<'a> Visitor<'a> for RulePolicyScopeDiagnosticsEntryVisitor {
            type Value = RulePolicyScopeDiagnosticsEntry;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut dropped_fields: Option<
                    Vec<crate::datadogV2::model::RulePolicyScopeDiagnosticsTerm>,
                > = None;
                let mut kind: Option<String> = None;
                let mut unsupported_nodes: Option<
                    Vec<crate::datadogV2::model::RulePolicyScopeDiagnosticsTerm>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "dropped_fields" => {
                            dropped_fields =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "unsupported_nodes" => {
                            if v.is_null() {
                                continue;
                            }
                            unsupported_nodes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let dropped_fields =
                    dropped_fields.ok_or_else(|| M::Error::missing_field("dropped_fields"))?;
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;

                let content = RulePolicyScopeDiagnosticsEntry {
                    dropped_fields,
                    kind,
                    unsupported_nodes,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RulePolicyScopeDiagnosticsEntryVisitor)
    }
}
