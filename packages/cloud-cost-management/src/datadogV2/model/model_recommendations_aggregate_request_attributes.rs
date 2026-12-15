// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The recommendations to aggregate, and what to compute over them.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsAggregateRequestAttributes {
    /// Values to compute for each bucket. At least one is required, and at most 10 are supported.
    #[serde(rename = "computes")]
    pub computes: Vec<crate::datadogV2::model::RecommendationsAggregateCompute>,
    /// Filter expression selecting the recommendations, as in `SearchCostRecommendations`.
    #[serde(rename = "filter")]
    pub filter: Option<String>,
    /// Start of the time range to read, inclusive. Accepts an ISO 8601 date and time (for example,
    /// `2026-11-30T12:00:00Z`; a time without an offset is UTC), a date (`2026-11-30`, read as 00:00 UTC),
    /// a Unix timestamp, or date math. A number is a Unix timestamp in seconds when that is at most
    /// 10 years after the current time, and in milliseconds otherwise. Date math starts from `now`, or
    /// from a timestamp followed by `||` (for example, `2026-11-30||+12h`), and applies any number of
    /// `+` or `-` steps (for example, `now-7d`) and `/` rounding steps (for example, `now/d`), with the
    /// units `y`, `M`, `w`, `d`, `h` or `H` (hours), `m`, `s`, and `ms`. A step number is at most
    /// 2147483647, and smaller limits apply to some units. Rounding moves `from` back to the start of
    /// the unit. Times are resolved to the millisecond: a fractional time rounds up to the next
    /// millisecond, and `meta.window` shows the rounded range read. Times before 1970 or after 9999
    /// are rejected. Defaults to 1 day before `to`. A 1-day range holds exactly one generation, so
    /// leave out both `from` and `to` to aggregate the current recommendations.
    #[serde(rename = "from")]
    pub from: Option<String>,
    /// Fields to group by, outermost first. Each bucket has one value per field. Without `group_by`, the
    /// response has one bucket, or one per currency with a monetary compute, and none when no
    /// recommendations match.
    #[serde(rename = "group_by")]
    pub group_by: Option<Vec<crate::datadogV2::model::RecommendationsAggregateGroupBy>>,
    /// Recommendations scope. Defaults to `ccm`; use `experiment` for experimental recommendations
    /// or `*` for both. An empty value is treated as `ccm`.
    #[serde(rename = "scope")]
    pub scope: Option<crate::datadogV2::model::RecommendationsFilterRequestScope>,
    /// End of the time range to read, exclusive, in the same formats as `from`. Rounding moves `to`
    /// forward to the end of the unit. Defaults to now. `from` must be before `to`. A range that holds
    /// no whole millisecond or no generation returns no buckets, with every compute in `missing_computes`.
    #[serde(rename = "to")]
    pub to: Option<String>,
    /// Status view to aggregate: `all`, `active` (not dismissed), `dismissed`, `open`, `in-progress`, or
    /// `completed`. Defaults to `all`.
    #[serde(rename = "view")]
    pub view: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsAggregateRequestAttributes {
    pub fn new(
        computes: Vec<crate::datadogV2::model::RecommendationsAggregateCompute>,
    ) -> RecommendationsAggregateRequestAttributes {
        RecommendationsAggregateRequestAttributes {
            computes,
            filter: None,
            from: None,
            group_by: None,
            scope: None,
            to: None,
            view: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn filter(mut self, value: String) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn from(mut self, value: String) -> Self {
        self.from = Some(value);
        self
    }

    pub fn group_by(
        mut self,
        value: Vec<crate::datadogV2::model::RecommendationsAggregateGroupBy>,
    ) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn scope(
        mut self,
        value: crate::datadogV2::model::RecommendationsFilterRequestScope,
    ) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn to(mut self, value: String) -> Self {
        self.to = Some(value);
        self
    }

    pub fn view(mut self, value: String) -> Self {
        self.view = Some(value);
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

impl<'de> Deserialize<'de> for RecommendationsAggregateRequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsAggregateRequestAttributesVisitor;
        impl<'a> Visitor<'a> for RecommendationsAggregateRequestAttributesVisitor {
            type Value = RecommendationsAggregateRequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut computes: Option<
                    Vec<crate::datadogV2::model::RecommendationsAggregateCompute>,
                > = None;
                let mut filter: Option<String> = None;
                let mut from: Option<String> = None;
                let mut group_by: Option<
                    Vec<crate::datadogV2::model::RecommendationsAggregateGroupBy>,
                > = None;
                let mut scope: Option<crate::datadogV2::model::RecommendationsFilterRequestScope> =
                    None;
                let mut to: Option<String> = None;
                let mut view: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "computes" => {
                            computes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filter" => {
                            if v.is_null() {
                                continue;
                            }
                            filter = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "from" => {
                            if v.is_null() {
                                continue;
                            }
                            from = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_by" => {
                            if v.is_null() {
                                continue;
                            }
                            group_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope" => {
                            if v.is_null() {
                                continue;
                            }
                            scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _scope) = scope {
                                match _scope {
                                    crate::datadogV2::model::RecommendationsFilterRequestScope::UnparsedObject(_scope) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "to" => {
                            if v.is_null() {
                                continue;
                            }
                            to = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "view" => {
                            if v.is_null() {
                                continue;
                            }
                            view = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let computes = computes.ok_or_else(|| M::Error::missing_field("computes"))?;

                let content = RecommendationsAggregateRequestAttributes {
                    computes,
                    filter,
                    from,
                    group_by,
                    scope,
                    to,
                    view,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RecommendationsAggregateRequestAttributesVisitor)
    }
}
