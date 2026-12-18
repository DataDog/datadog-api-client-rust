// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a cross-rule filtering entry.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricFilteringEntryAttributes {
    /// IDs of the rules of the same kind that contain the entry. For except-prefix and except-metric-name entries, these are the rules that declare the entry, not where it applies: exemptions are global.
    #[serde(rename = "attached_policies")]
    pub attached_policies: Option<Vec<String>>,
    /// When the entry was added to the rule in Unix seconds.
    #[serde(rename = "updated_timestamp")]
    pub updated_timestamp: Option<i64>,
    /// Entry value. Prefix (`metric_<agent|server>_filtering_prefixes`) and except-prefix (`metric_<agent|server>_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores. Wildcard `*` (including match-all `*` and glob syntax such as `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed on writes. Exact metric name entries (`metric_<agent|server>_filtering_metric_names`, `metric_<agent|server>_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricFilteringEntryAttributes {
    pub fn new(value: String) -> MetricFilteringEntryAttributes {
        MetricFilteringEntryAttributes {
            attached_policies: None,
            updated_timestamp: None,
            value,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn attached_policies(mut self, value: Vec<String>) -> Self {
        self.attached_policies = Some(value);
        self
    }

    pub fn updated_timestamp(mut self, value: i64) -> Self {
        self.updated_timestamp = Some(value);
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

impl<'de> Deserialize<'de> for MetricFilteringEntryAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricFilteringEntryAttributesVisitor;
        impl<'a> Visitor<'a> for MetricFilteringEntryAttributesVisitor {
            type Value = MetricFilteringEntryAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attached_policies: Option<Vec<String>> = None;
                let mut updated_timestamp: Option<i64> = None;
                let mut value: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "attached_policies" => {
                            if v.is_null() {
                                continue;
                            }
                            attached_policies =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_timestamp" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_timestamp =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let value = value.ok_or_else(|| M::Error::missing_field("value"))?;

                let content = MetricFilteringEntryAttributes {
                    attached_policies,
                    updated_timestamp,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricFilteringEntryAttributesVisitor)
    }
}
