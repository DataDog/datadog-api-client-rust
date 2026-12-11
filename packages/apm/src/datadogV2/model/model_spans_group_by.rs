// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A group by rule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SpansGroupBy {
    /// The name of the facet to use (required).
    #[serde(rename = "facet")]
    pub facet: String,
    /// Used to perform a histogram computation (only for measure facets).
    /// Note: At most 100 buckets are allowed, the number of buckets is (max - min)/interval.
    #[serde(rename = "histogram")]
    pub histogram: Option<crate::datadogV2::model::SpansGroupByHistogram>,
    /// The maximum buckets to return for this group by.
    /// A request can generate at most 10,000 groups. Nested `group_by` entries multiply, so the
    /// product of their limits must stay within that bound. For example, two entries with a limit of 100 each
    /// produce up to 10,000 groups. With a `timeseries` compute, the number of groups multiplied by
    /// the number of time buckets must not exceed 400,000.
    #[serde(rename = "limit")]
    pub limit: Option<i64>,
    /// The value to use for spans that don't have the facet used to group by.
    /// Spans that lack the facet are left out of the results unless this is set.
    /// With several group-by entries, only spans that carry every facet without a `missing` value are counted,
    /// so a combined grouping can come back empty.
    #[serde(rename = "missing")]
    pub missing: Option<crate::datadogV2::model::SpansGroupByMissing>,
    /// A sort rule. With `type: alphabetical` (the default), buckets are sorted by facet value
    /// and only `order` is allowed. With `type: measure`, buckets are sorted by a computed value:
    /// set `aggregation`, and set `metric` unless the aggregation is `count`.
    #[serde(rename = "sort")]
    pub sort: Option<crate::datadogV2::model::SpansAggregateSort>,
    /// A resulting object to put the given computes in over all the matching records.
    #[serde(rename = "total")]
    pub total: Option<crate::datadogV2::model::SpansGroupByTotal>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SpansGroupBy {
    pub fn new(facet: String) -> SpansGroupBy {
        SpansGroupBy {
            facet,
            histogram: None,
            limit: None,
            missing: None,
            sort: None,
            total: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn histogram(mut self, value: crate::datadogV2::model::SpansGroupByHistogram) -> Self {
        self.histogram = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn missing(mut self, value: crate::datadogV2::model::SpansGroupByMissing) -> Self {
        self.missing = Some(value);
        self
    }

    pub fn sort(mut self, value: crate::datadogV2::model::SpansAggregateSort) -> Self {
        self.sort = Some(value);
        self
    }

    pub fn total(mut self, value: crate::datadogV2::model::SpansGroupByTotal) -> Self {
        self.total = Some(value);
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

impl<'de> Deserialize<'de> for SpansGroupBy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SpansGroupByVisitor;
        impl<'a> Visitor<'a> for SpansGroupByVisitor {
            type Value = SpansGroupBy;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut facet: Option<String> = None;
                let mut histogram: Option<crate::datadogV2::model::SpansGroupByHistogram> = None;
                let mut limit: Option<i64> = None;
                let mut missing: Option<crate::datadogV2::model::SpansGroupByMissing> = None;
                let mut sort: Option<crate::datadogV2::model::SpansAggregateSort> = None;
                let mut total: Option<crate::datadogV2::model::SpansGroupByTotal> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "facet" => {
                            facet = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "histogram" => {
                            if v.is_null() {
                                continue;
                            }
                            histogram = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "limit" => {
                            if v.is_null() {
                                continue;
                            }
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "missing" => {
                            if v.is_null() {
                                continue;
                            }
                            missing = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _missing) = missing {
                                match _missing {
                                    crate::datadogV2::model::SpansGroupByMissing::UnparsedObject(_missing) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "sort" => {
                            if v.is_null() {
                                continue;
                            }
                            sort = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total" => {
                            if v.is_null() {
                                continue;
                            }
                            total = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _total) = total {
                                match _total {
                                    crate::datadogV2::model::SpansGroupByTotal::UnparsedObject(
                                        _total,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let facet = facet.ok_or_else(|| M::Error::missing_field("facet"))?;

                let content = SpansGroupBy {
                    facet,
                    histogram,
                    limit,
                    missing,
                    sort,
                    total,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SpansGroupByVisitor)
    }
}
