// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Journey Map query visualizing paths between two funnel steps.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BetweenModeQuery {
    /// Between Mode Query Conversion Type.
    #[serde(rename = "conversion_type")]
    pub conversion_type: Option<crate::datadogV1_20270101::model::BetweenModeQueryConversionType>,
    /// Between Mode Query Counting Method.
    #[serde(rename = "counting_method")]
    pub counting_method: Option<crate::datadogV1_20270101::model::BetweenModeQueryCountingMethod>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::BetweenModeQueryDataSource,
    /// Max nodes shown per step
    #[serde(rename = "entries_per_step")]
    pub entries_per_step: Option<f64>,
    /// Filters intermediate events by type
    #[serde(rename = "event_filter")]
    pub event_filter: Option<String>,
    /// Expanded prefixes.
    #[serde(rename = "expanded_prefixes")]
    pub expanded_prefixes:
        Option<Vec<crate::datadogV1_20270101::model::BetweenModeQueryExpandedPrefixesItem>>,
    /// Grouping rules for aggregating results.
    #[serde(rename = "group_by")]
    pub group_by: Option<Vec<crate::datadogV1_20270101::model::JourneyMapGroupBy>>,
    /// Between Mode Query Sampling.
    #[serde(rename = "sampling")]
    pub sampling: Option<crate::datadogV1_20270101::model::BetweenModeQuerySampling>,
    /// User Journey Search.
    #[serde(rename = "search")]
    pub search: crate::datadogV1_20270101::model::UserJourneySearch,
    /// Between Mode Query Target.
    #[serde(rename = "target")]
    pub target: crate::datadogV1_20270101::model::BetweenModeQueryTarget,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl BetweenModeQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::BetweenModeQueryDataSource,
        search: crate::datadogV1_20270101::model::UserJourneySearch,
        target: crate::datadogV1_20270101::model::BetweenModeQueryTarget,
    ) -> BetweenModeQuery {
        BetweenModeQuery {
            conversion_type: None,
            counting_method: None,
            data_source,
            entries_per_step: None,
            event_filter: None,
            expanded_prefixes: None,
            group_by: None,
            sampling: None,
            search,
            target,
            _unparsed: false,
        }
    }

    pub fn conversion_type(
        mut self,
        value: crate::datadogV1_20270101::model::BetweenModeQueryConversionType,
    ) -> Self {
        self.conversion_type = Some(value);
        self
    }

    pub fn counting_method(
        mut self,
        value: crate::datadogV1_20270101::model::BetweenModeQueryCountingMethod,
    ) -> Self {
        self.counting_method = Some(value);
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

    pub fn expanded_prefixes(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::BetweenModeQueryExpandedPrefixesItem>,
    ) -> Self {
        self.expanded_prefixes = Some(value);
        self
    }

    pub fn group_by(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::JourneyMapGroupBy>,
    ) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn sampling(
        mut self,
        value: crate::datadogV1_20270101::model::BetweenModeQuerySampling,
    ) -> Self {
        self.sampling = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for BetweenModeQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BetweenModeQueryVisitor;
        impl<'a> Visitor<'a> for BetweenModeQueryVisitor {
            type Value = BetweenModeQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut conversion_type: Option<
                    crate::datadogV1_20270101::model::BetweenModeQueryConversionType,
                > = None;
                let mut counting_method: Option<
                    crate::datadogV1_20270101::model::BetweenModeQueryCountingMethod,
                > = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::BetweenModeQueryDataSource,
                > = None;
                let mut entries_per_step: Option<f64> = None;
                let mut event_filter: Option<String> = None;
                let mut expanded_prefixes: Option<
                    Vec<crate::datadogV1_20270101::model::BetweenModeQueryExpandedPrefixesItem>,
                > = None;
                let mut group_by: Option<Vec<crate::datadogV1_20270101::model::JourneyMapGroupBy>> =
                    None;
                let mut sampling: Option<
                    crate::datadogV1_20270101::model::BetweenModeQuerySampling,
                > = None;
                let mut search: Option<crate::datadogV1_20270101::model::UserJourneySearch> = None;
                let mut target: Option<crate::datadogV1_20270101::model::BetweenModeQueryTarget> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "conversion_type" => {
                            if v.is_null() {
                                continue;
                            }
                            conversion_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _conversion_type) = conversion_type {
                                match _conversion_type {
                                    crate::datadogV1_20270101::model::BetweenModeQueryConversionType::UnparsedObject(_conversion_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "counting_method" => {
                            if v.is_null() {
                                continue;
                            }
                            counting_method =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _counting_method) = counting_method {
                                match _counting_method {
                                    crate::datadogV1_20270101::model::BetweenModeQueryCountingMethod::UnparsedObject(_counting_method) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::BetweenModeQueryDataSource::UnparsedObject(_data_source) => {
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
                        "expanded_prefixes" => {
                            if v.is_null() {
                                continue;
                            }
                            expanded_prefixes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_by" => {
                            if v.is_null() {
                                continue;
                            }
                            group_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sampling" => {
                            if v.is_null() {
                                continue;
                            }
                            sampling = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "search" => {
                            search = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let search = search.ok_or_else(|| M::Error::missing_field("search"))?;
                let target = target.ok_or_else(|| M::Error::missing_field("target"))?;

                let content = BetweenModeQuery {
                    conversion_type,
                    counting_method,
                    data_source,
                    entries_per_step,
                    event_filter,
                    expanded_prefixes,
                    group_by,
                    sampling,
                    search,
                    target,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(BetweenModeQueryVisitor)
    }
}
