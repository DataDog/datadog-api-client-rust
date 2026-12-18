// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Entry of a Server filtering rule write. Prefix (`metric_server_filtering_prefixes`) and except-prefix (`metric_server_filtering_except_prefixes`) entries must be literal metric-name prefixes ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores. Wildcard `*` (including match-all `*` and glob syntax such as `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed on writes. Exact metric name entries (`metric_server_filtering_metric_names`, `metric_server_filtering_except_metric_names`) remain exact metric names with no trailing dot required.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MetricServerFilteringEntryInput {
    /// Server filtering entry type.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::MetricServerFilteringEntryType,
    /// Entry value. For `metric_server_filtering_prefixes` and `metric_server_filtering_except_prefixes`, the value must be a literal metric-name prefix ending in `.` (for example, `myapp.` or `a.b.`), starting with a letter and containing only letters, digits, periods, and underscores; wildcard `*` (including match-all `*` and `myapp.*`) and partial prefixes without a trailing dot (such as `s` or `myapp`) are not allowed on writes. For `metric_server_filtering_metric_names` and `metric_server_filtering_except_metric_names`, an exact metric name (no trailing dot required).
    #[serde(rename = "value")]
    pub value: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MetricServerFilteringEntryInput {
    pub fn new(
        type_: crate::datadogV2::model::MetricServerFilteringEntryType,
        value: String,
    ) -> MetricServerFilteringEntryInput {
        MetricServerFilteringEntryInput {
            type_,
            value,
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

impl<'de> Deserialize<'de> for MetricServerFilteringEntryInput {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MetricServerFilteringEntryInputVisitor;
        impl<'a> Visitor<'a> for MetricServerFilteringEntryInputVisitor {
            type Value = MetricServerFilteringEntryInput;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut type_: Option<crate::datadogV2::model::MetricServerFilteringEntryType> =
                    None;
                let mut value: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::MetricServerFilteringEntryType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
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
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;
                let value = value.ok_or_else(|| M::Error::missing_field("value"))?;

                let content = MetricServerFilteringEntryInput {
                    type_,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MetricServerFilteringEntryInputVisitor)
    }
}
