// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Group-by configuration for user journey and funnel queries.
/// Extends EventsGroupBy with optional source and target fields.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UserJourneyGroupBy {
    /// Facet or attribute name.
    #[serde(rename = "facet")]
    pub facet: String,
    /// Limit.
    #[serde(rename = "limit")]
    pub limit: Option<f64>,
    /// whether to exclude an "N/A" group aggregating all events which are missing the grouping facet
    #[serde(rename = "should_exclude_missing")]
    pub should_exclude_missing: Option<bool>,
    /// Formula And Function Event Query Group By Sort.
    #[serde(rename = "sort")]
    pub sort: Option<crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupBySort>,
    /// Source.
    #[serde(rename = "source")]
    pub source: Option<String>,
    /// Targets either a specific step or a path between steps in a funnel analysis for FormulaGraphQuery `compute` or `group_by`.
    ///
    /// Use this for flexible queries that focus on either individual steps or transitions between them in the graph.
    #[serde(rename = "target")]
    pub target: Option<crate::datadogV1_20270101::model::GraphTarget>,
    /// Value filters.
    #[serde(rename = "value_filters")]
    pub value_filters: Option<Vec<String>>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl UserJourneyGroupBy {
    pub fn new(facet: String) -> UserJourneyGroupBy {
        UserJourneyGroupBy {
            facet,
            limit: None,
            should_exclude_missing: None,
            sort: None,
            source: None,
            target: None,
            value_filters: None,
            _unparsed: false,
        }
    }

    pub fn limit(mut self, value: f64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn should_exclude_missing(mut self, value: bool) -> Self {
        self.should_exclude_missing = Some(value);
        self
    }

    pub fn sort(
        mut self,
        value: crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupBySort,
    ) -> Self {
        self.sort = Some(value);
        self
    }

    pub fn source(mut self, value: String) -> Self {
        self.source = Some(value);
        self
    }

    pub fn target(mut self, value: crate::datadogV1_20270101::model::GraphTarget) -> Self {
        self.target = Some(value);
        self
    }

    pub fn value_filters(mut self, value: Vec<String>) -> Self {
        self.value_filters = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for UserJourneyGroupBy {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct UserJourneyGroupByVisitor;
        impl<'a> Visitor<'a> for UserJourneyGroupByVisitor {
            type Value = UserJourneyGroupBy;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut facet: Option<String> = None;
                let mut limit: Option<f64> = None;
                let mut should_exclude_missing: Option<bool> = None;
                let mut sort: Option<
                    crate::datadogV1_20270101::model::FormulaAndFunctionEventQueryGroupBySort,
                > = None;
                let mut source: Option<String> = None;
                let mut target: Option<crate::datadogV1_20270101::model::GraphTarget> = None;
                let mut value_filters: Option<Vec<String>> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "facet" => {
                            facet = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "limit" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            limit = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "should_exclude_missing" => {
                            if v.is_null() {
                                continue;
                            }
                            should_exclude_missing =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sort" => {
                            if v.is_null() {
                                continue;
                            }
                            sort = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            if v.is_null() {
                                continue;
                            }
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "target" => {
                            if v.is_null() {
                                continue;
                            }
                            target = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _target) = target {
                                match _target {
                                    crate::datadogV1_20270101::model::GraphTarget::UnparsedObject(_target) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "value_filters" => {
                            if v.is_null() {
                                continue;
                            }
                            value_filters =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let facet = facet.ok_or_else(|| M::Error::missing_field("facet"))?;

                let content = UserJourneyGroupBy {
                    facet,
                    limit,
                    should_exclude_missing,
                    sort,
                    source,
                    target,
                    value_filters,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(UserJourneyGroupByVisitor)
    }
}
