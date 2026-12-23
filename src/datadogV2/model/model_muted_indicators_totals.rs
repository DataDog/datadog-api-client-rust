// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Number of muted indicators matching the query, broken down by scope. An indicator muted both
/// globally and by the organization counts toward `all`, `global`, and `org`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MutedIndicatorsTotals {
    /// Number of matching indicators, regardless of scope.
    #[serde(rename = "all")]
    pub all: i64,
    /// Number of matching indicators on the global known-good list.
    #[serde(rename = "global")]
    pub global: i64,
    /// Number of matching indicators muted by the organization.
    #[serde(rename = "org")]
    pub org: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MutedIndicatorsTotals {
    pub fn new(all: i64, global: i64, org: i64) -> MutedIndicatorsTotals {
        MutedIndicatorsTotals {
            all,
            global,
            org,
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

impl<'de> Deserialize<'de> for MutedIndicatorsTotals {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MutedIndicatorsTotalsVisitor;
        impl<'a> Visitor<'a> for MutedIndicatorsTotalsVisitor {
            type Value = MutedIndicatorsTotals;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut all: Option<i64> = None;
                let mut global: Option<i64> = None;
                let mut org: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "all" => {
                            all = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "global" => {
                            global = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "org" => {
                            org = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let all = all.ok_or_else(|| M::Error::missing_field("all"))?;
                let global = global.ok_or_else(|| M::Error::missing_field("global"))?;
                let org = org.ok_or_else(|| M::Error::missing_field("org"))?;

                let content = MutedIndicatorsTotals {
                    all,
                    global,
                    org,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MutedIndicatorsTotalsVisitor)
    }
}
