// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A field to group recommendations by.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsAggregateGroupBy {
    /// Field to group by: `@a.b` for an attribute or a bare name for a tag (for example, `team`). Group by
    /// `@cloud_provider` along with `@resource_type`, because a resource type name isn't unique across
    /// cloud providers.
    #[serde(rename = "expression")]
    pub expression: String,
    /// Maximum number of buckets of this field within each bucket of the fields before it. The product
    /// of the limits of all fields can't exceed 10,000. With a monetary compute, the buckets are also
    /// grouped by currency with a limit of 5 (6 when a field has `total`), so the product of the other
    /// limits can't exceed 2,000 (1,666).
    #[serde(rename = "limit")]
    pub limit: Option<i64>,
    /// The value to group recommendations under when they don't have the field. Can't be `__TOTAL__`,
    /// which labels total buckets.
    #[serde(rename = "missing")]
    pub missing: Option<String>,
    /// Order of the buckets of one `group_by` field. Without a sort, buckets are ordered alphabetically, in
    /// ascending order. A sort without `order` is descending.
    #[serde(rename = "sort")]
    pub sort: Option<crate::datadogV2::model::RecommendationsAggregateSort>,
    /// If true, adds buckets with the value `__TOTAL__` for this field, holding the computes over all of
    /// its values. With a timeseries compute, only the first `group_by` field can have `total`.
    #[serde(rename = "total")]
    pub total: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsAggregateGroupBy {
    pub fn new(expression: String) -> RecommendationsAggregateGroupBy {
        RecommendationsAggregateGroupBy {
            expression,
            limit: None,
            missing: None,
            sort: None,
            total: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn missing(mut self, value: String) -> Self {
        self.missing = Some(value);
        self
    }

    pub fn sort(mut self, value: crate::datadogV2::model::RecommendationsAggregateSort) -> Self {
        self.sort = Some(value);
        self
    }

    pub fn total(mut self, value: bool) -> Self {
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

impl<'de> Deserialize<'de> for RecommendationsAggregateGroupBy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsAggregateGroupByVisitor;
        impl<'a> Visitor<'a> for RecommendationsAggregateGroupByVisitor {
            type Value = RecommendationsAggregateGroupBy;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut expression: Option<String> = None;
                let mut limit: Option<i64> = None;
                let mut missing: Option<String> = None;
                let mut sort: Option<crate::datadogV2::model::RecommendationsAggregateSort> = None;
                let mut total: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "expression" => {
                            expression = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let expression = expression.ok_or_else(|| M::Error::missing_field("expression"))?;

                let content = RecommendationsAggregateGroupBy {
                    expression,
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

        deserializer.deserialize_any(RecommendationsAggregateGroupByVisitor)
    }
}
