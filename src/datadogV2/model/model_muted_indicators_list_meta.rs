// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Pagination metadata for the muted indicators list.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MutedIndicatorsListMeta {
    /// Whether more results are available after this page.
    #[serde(rename = "has_more")]
    pub has_more: bool,
    /// Number of indicators matching the query.
    #[serde(rename = "total")]
    pub total: i64,
    /// Number of muted indicators matching the query, broken down by scope. An indicator muted both
    /// globally and by the organization counts toward `all`, `global`, and `org`.
    #[serde(rename = "totals")]
    pub totals: crate::datadogV2::model::MutedIndicatorsTotals,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl MutedIndicatorsListMeta {
    pub fn new(
        has_more: bool,
        total: i64,
        totals: crate::datadogV2::model::MutedIndicatorsTotals,
    ) -> MutedIndicatorsListMeta {
        MutedIndicatorsListMeta {
            has_more,
            total,
            totals,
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

impl<'de> Deserialize<'de> for MutedIndicatorsListMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct MutedIndicatorsListMetaVisitor;
        impl<'a> Visitor<'a> for MutedIndicatorsListMetaVisitor {
            type Value = MutedIndicatorsListMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut has_more: Option<bool> = None;
                let mut total: Option<i64> = None;
                let mut totals: Option<crate::datadogV2::model::MutedIndicatorsTotals> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "has_more" => {
                            has_more = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total" => {
                            total = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "totals" => {
                            totals = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let has_more = has_more.ok_or_else(|| M::Error::missing_field("has_more"))?;
                let total = total.ok_or_else(|| M::Error::missing_field("total"))?;
                let totals = totals.ok_or_else(|| M::Error::missing_field("totals"))?;

                let content = MutedIndicatorsListMeta {
                    has_more,
                    total,
                    totals,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(MutedIndicatorsListMetaVisitor)
    }
}
