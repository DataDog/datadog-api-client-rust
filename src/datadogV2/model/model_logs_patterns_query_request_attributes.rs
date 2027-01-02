// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Settings of the logs patterns query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LogsPatternsQueryRequestAttributes {
    /// The search and filter query settings
    #[serde(rename = "filter")]
    pub filter: Option<crate::datadogV2::model::LogsQueryFilter>,
    /// Log attributes whose values split the patterns into separate groups.
    /// Defaults to `["service", "status"]` when omitted. With an empty array, the patterns
    /// are not grouped.
    #[serde(rename = "group_by")]
    pub group_by: Option<Vec<String>>,
    /// Options that control how the patterns are computed.
    #[serde(rename = "options")]
    pub options: Option<crate::datadogV2::model::LogsPatternsQueryOptions>,
    /// Log attribute whose text is grouped into patterns.
    #[serde(rename = "pattern_field")]
    pub pattern_field: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LogsPatternsQueryRequestAttributes {
    pub fn new() -> LogsPatternsQueryRequestAttributes {
        LogsPatternsQueryRequestAttributes {
            filter: None,
            group_by: None,
            options: None,
            pattern_field: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn filter(mut self, value: crate::datadogV2::model::LogsQueryFilter) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn group_by(mut self, value: Vec<String>) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn options(mut self, value: crate::datadogV2::model::LogsPatternsQueryOptions) -> Self {
        self.options = Some(value);
        self
    }

    pub fn pattern_field(mut self, value: String) -> Self {
        self.pattern_field = Some(value);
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

impl Default for LogsPatternsQueryRequestAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for LogsPatternsQueryRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LogsPatternsQueryRequestAttributesVisitor;
        impl<'a> Visitor<'a> for LogsPatternsQueryRequestAttributesVisitor {
            type Value = LogsPatternsQueryRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut filter: Option<crate::datadogV2::model::LogsQueryFilter> = None;
                let mut group_by: Option<Vec<String>> = None;
                let mut options: Option<crate::datadogV2::model::LogsPatternsQueryOptions> = None;
                let mut pattern_field: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "filter" => {
                            if v.is_null() {
                                continue;
                            }
                            filter = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_by" => {
                            if v.is_null() {
                                continue;
                            }
                            group_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "options" => {
                            if v.is_null() {
                                continue;
                            }
                            options = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pattern_field" => {
                            if v.is_null() {
                                continue;
                            }
                            pattern_field =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = LogsPatternsQueryRequestAttributes {
                    filter,
                    group_by,
                    options,
                    pattern_field,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LogsPatternsQueryRequestAttributesVisitor)
    }
}
