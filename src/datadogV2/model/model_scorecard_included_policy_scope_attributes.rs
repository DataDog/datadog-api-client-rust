// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a policy scope.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScorecardIncludedPolicyScopeAttributes {
    /// One entry per entity kind.
    #[serde(rename = "scopes")]
    pub scopes: Option<Vec<crate::datadogV2::model::ScorecardPolicyScopeEntry>>,
    /// The entity kinds the scope can use. Set only on built-in rules, which cannot be scoped to other kinds.
    #[serde(rename = "supported_kinds")]
    pub supported_kinds: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ScorecardIncludedPolicyScopeAttributes {
    pub fn new() -> ScorecardIncludedPolicyScopeAttributes {
        ScorecardIncludedPolicyScopeAttributes {
            scopes: None,
            supported_kinds: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn scopes(
        mut self,
        value: Vec<crate::datadogV2::model::ScorecardPolicyScopeEntry>,
    ) -> Self {
        self.scopes = Some(value);
        self
    }

    pub fn supported_kinds(mut self, value: Vec<String>) -> Self {
        self.supported_kinds = Some(value);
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

impl Default for ScorecardIncludedPolicyScopeAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ScorecardIncludedPolicyScopeAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ScorecardIncludedPolicyScopeAttributesVisitor;
        impl<'a> Visitor<'a> for ScorecardIncludedPolicyScopeAttributesVisitor {
            type Value = ScorecardIncludedPolicyScopeAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut scopes: Option<Vec<crate::datadogV2::model::ScorecardPolicyScopeEntry>> =
                    None;
                let mut supported_kinds: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "scopes" => {
                            if v.is_null() {
                                continue;
                            }
                            scopes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "supported_kinds" => {
                            if v.is_null() {
                                continue;
                            }
                            supported_kinds =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ScorecardIncludedPolicyScopeAttributes {
                    scopes,
                    supported_kinds,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ScorecardIncludedPolicyScopeAttributesVisitor)
    }
}
