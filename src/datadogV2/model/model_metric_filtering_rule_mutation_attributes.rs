// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Result of a create, replace, or update of a filtering rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricFilteringRuleMutationAttributes {
    /// Number of requested entries that were filtered out and not saved.
    #[serde(rename = "filtered_out_entries_count")]
    pub filtered_out_entries_count: i64,
    /// Human-readable message about the filtered out entries. Omitted when `filtered_out_entries_count` is `0`.
    #[serde(rename = "filtered_out_entries_message")]
    pub filtered_out_entries_message: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricFilteringRuleMutationAttributes {
    pub fn new(filtered_out_entries_count: i64) -> MetricFilteringRuleMutationAttributes {
        MetricFilteringRuleMutationAttributes {
            filtered_out_entries_count,
            filtered_out_entries_message: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn filtered_out_entries_message(mut self, value: String) -> Self {
        self.filtered_out_entries_message = Some(value);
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

impl<'de> Deserialize<'de> for MetricFilteringRuleMutationAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricFilteringRuleMutationAttributesVisitor;
        impl<'a> Visitor<'a> for MetricFilteringRuleMutationAttributesVisitor {
            type Value = MetricFilteringRuleMutationAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut filtered_out_entries_count: Option<i64> = None;
                let mut filtered_out_entries_message: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "filtered_out_entries_count" => {
                            filtered_out_entries_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filtered_out_entries_message" => {
                            if v.is_null() {
                                continue;
                            }
                            filtered_out_entries_message =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let filtered_out_entries_count = filtered_out_entries_count
                    .ok_or_else(|| M::Error::missing_field("filtered_out_entries_count"))?;

                let content = MetricFilteringRuleMutationAttributes {
                    filtered_out_entries_count,
                    filtered_out_entries_message,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricFilteringRuleMutationAttributesVisitor)
    }
}
