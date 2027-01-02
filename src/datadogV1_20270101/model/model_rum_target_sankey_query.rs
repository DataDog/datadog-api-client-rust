// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// When only the target is set, we can customize the number of steps of the sankey.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RumTargetSankeyQuery {
    /// Audience Filters.
    #[serde(rename = "audience_filters")]
    pub audience_filters: Option<crate::datadogV1_20270101::model::AudienceFilters>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::RumTargetSankeyQueryDataSource,
    /// Entries per step.
    #[serde(rename = "entries_per_step")]
    pub entries_per_step: Option<f64>,
    /// Event filter.
    #[serde(rename = "event_filter")]
    pub event_filter: Option<String>,
    /// Rum Target Sankey Query Join Keys.
    #[serde(rename = "join_keys")]
    pub join_keys: Option<crate::datadogV1_20270101::model::RumTargetSankeyQueryJoinKeys>,
    /// Display or operating mode.
    #[serde(rename = "mode")]
    pub mode: crate::datadogV1_20270101::model::RumTargetSankeyQueryMode,
    /// Maximum number of steps before the target. Default is 5 in the backend.
    #[serde(rename = "number_of_steps")]
    pub number_of_steps: Option<f64>,
    /// Occurrence Filter.
    #[serde(rename = "occurrences")]
    pub occurrences: Option<crate::datadogV1_20270101::model::OccurrenceFilter>,
    /// Query string used to filter results.
    #[serde(rename = "query_string")]
    pub query_string: String,
    /// Rum Target Sankey Query Sampling.
    #[serde(rename = "sampling")]
    pub sampling: Option<crate::datadogV1_20270101::model::RumTargetSankeyQuerySampling>,
    /// Subquery id.
    #[serde(rename = "subquery_id")]
    pub subquery_id: Option<String>,
    /// Determines the end of the sankey
    #[serde(rename = "target")]
    pub target: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RumTargetSankeyQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::RumTargetSankeyQueryDataSource,
        mode: crate::datadogV1_20270101::model::RumTargetSankeyQueryMode,
        query_string: String,
        target: String,
    ) -> RumTargetSankeyQuery {
        RumTargetSankeyQuery {
            audience_filters: None,
            data_source,
            entries_per_step: None,
            event_filter: None,
            join_keys: None,
            mode,
            number_of_steps: None,
            occurrences: None,
            query_string,
            sampling: None,
            subquery_id: None,
            target,
            _unparsed: false,
        }
    }

    pub fn audience_filters(
        mut self,
        value: crate::datadogV1_20270101::model::AudienceFilters,
    ) -> Self {
        self.audience_filters = Some(value);
        self
    }

    pub fn entries_per_step(mut self, value: f64) -> Self {
        self.entries_per_step = Some(value);
        self
    }

    pub fn event_filter(mut self, value: String) -> Self {
        self.event_filter = Some(value);
        self
    }

    pub fn join_keys(
        mut self,
        value: crate::datadogV1_20270101::model::RumTargetSankeyQueryJoinKeys,
    ) -> Self {
        self.join_keys = Some(value);
        self
    }

    pub fn number_of_steps(mut self, value: f64) -> Self {
        self.number_of_steps = Some(value);
        self
    }

    pub fn occurrences(
        mut self,
        value: crate::datadogV1_20270101::model::OccurrenceFilter,
    ) -> Self {
        self.occurrences = Some(value);
        self
    }

    pub fn sampling(
        mut self,
        value: crate::datadogV1_20270101::model::RumTargetSankeyQuerySampling,
    ) -> Self {
        self.sampling = Some(value);
        self
    }

    pub fn subquery_id(mut self, value: String) -> Self {
        self.subquery_id = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for RumTargetSankeyQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RumTargetSankeyQueryVisitor;
        impl<'a> Visitor<'a> for RumTargetSankeyQueryVisitor {
            type Value = RumTargetSankeyQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut audience_filters: Option<
                    crate::datadogV1_20270101::model::AudienceFilters,
                > = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::RumTargetSankeyQueryDataSource,
                > = None;
                let mut entries_per_step: Option<f64> = None;
                let mut event_filter: Option<String> = None;
                let mut join_keys: Option<
                    crate::datadogV1_20270101::model::RumTargetSankeyQueryJoinKeys,
                > = None;
                let mut mode: Option<crate::datadogV1_20270101::model::RumTargetSankeyQueryMode> =
                    None;
                let mut number_of_steps: Option<f64> = None;
                let mut occurrences: Option<crate::datadogV1_20270101::model::OccurrenceFilter> =
                    None;
                let mut query_string: Option<String> = None;
                let mut sampling: Option<
                    crate::datadogV1_20270101::model::RumTargetSankeyQuerySampling,
                > = None;
                let mut subquery_id: Option<String> = None;
                let mut target: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "audience_filters" => {
                            if v.is_null() {
                                continue;
                            }
                            audience_filters =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::RumTargetSankeyQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "entries_per_step" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            entries_per_step =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "event_filter" => {
                            if v.is_null() {
                                continue;
                            }
                            event_filter =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "join_keys" => {
                            if v.is_null() {
                                continue;
                            }
                            join_keys = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "mode" => {
                            mode = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _mode) = mode {
                                match _mode {
                                    crate::datadogV1_20270101::model::RumTargetSankeyQueryMode::UnparsedObject(_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "number_of_steps" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            number_of_steps =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "occurrences" => {
                            if v.is_null() {
                                continue;
                            }
                            occurrences =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_string" => {
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampling" => {
                            if v.is_null() {
                                continue;
                            }
                            sampling = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "subquery_id" => {
                            if v.is_null() {
                                continue;
                            }
                            subquery_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "target" => {
                            target = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let mode = mode.ok_or_else(|| M::Error::missing_field("mode"))?;
                let query_string =
                    query_string.ok_or_else(|| M::Error::missing_field("query_string"))?;
                let target = target.ok_or_else(|| M::Error::missing_field("target"))?;

                let content = RumTargetSankeyQuery {
                    audience_filters,
                    data_source,
                    entries_per_step,
                    event_filter,
                    join_keys,
                    mode,
                    number_of_steps,
                    occurrences,
                    query_string,
                    sampling,
                    subquery_id,
                    target,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RumTargetSankeyQueryVisitor)
    }
}
