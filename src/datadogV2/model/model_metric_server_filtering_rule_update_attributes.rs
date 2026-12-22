// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Server filtering rule update attributes.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricServerFilteringRuleUpdateAttributes {
    /// Entries to add.
    #[serde(rename = "entries_to_add")]
    pub entries_to_add: Option<Vec<crate::datadogV2::model::MetricServerFilteringEntryInput>>,
    /// Entries to remove.
    #[serde(rename = "entries_to_remove")]
    pub entries_to_remove: Option<Vec<crate::datadogV2::model::MetricServerFilteringEntryInput>>,
    /// Name of the filtering rule.
    #[serde(rename = "name")]
    pub name: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricServerFilteringRuleUpdateAttributes {
    pub fn new() -> MetricServerFilteringRuleUpdateAttributes {
        MetricServerFilteringRuleUpdateAttributes {
            entries_to_add: None,
            entries_to_remove: None,
            name: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn entries_to_add(
        mut self,
        value: Vec<crate::datadogV2::model::MetricServerFilteringEntryInput>,
    ) -> Self {
        self.entries_to_add = Some(value);
        self
    }

    pub fn entries_to_remove(
        mut self,
        value: Vec<crate::datadogV2::model::MetricServerFilteringEntryInput>,
    ) -> Self {
        self.entries_to_remove = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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

impl Default for MetricServerFilteringRuleUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for MetricServerFilteringRuleUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricServerFilteringRuleUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for MetricServerFilteringRuleUpdateAttributesVisitor {
            type Value = MetricServerFilteringRuleUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut entries_to_add: Option<
                    Vec<crate::datadogV2::model::MetricServerFilteringEntryInput>,
                > = None;
                let mut entries_to_remove: Option<
                    Vec<crate::datadogV2::model::MetricServerFilteringEntryInput>,
                > = None;
                let mut name: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "entries_to_add" => {
                            if v.is_null() {
                                continue;
                            }
                            entries_to_add =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "entries_to_remove" => {
                            if v.is_null() {
                                continue;
                            }
                            entries_to_remove =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = MetricServerFilteringRuleUpdateAttributes {
                    entries_to_add,
                    entries_to_remove,
                    name,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricServerFilteringRuleUpdateAttributesVisitor)
    }
}
