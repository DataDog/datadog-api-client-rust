// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// User Journey Funnel Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UserJourneyFunnelQuery {
    /// Aggregation computation configuration.
    #[serde(rename = "compute")]
    pub compute: crate::datadogV1_20270101::model::UserJourneyFunnelQueryCompute,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::UserJourneyFunnelQueryDataSource,
    /// Whether to exclude anonymous traffic.
    #[serde(rename = "exclude_anonymous_traffic")]
    pub exclude_anonymous_traffic: Option<bool>,
    /// Grouping rules for aggregating results.
    #[serde(rename = "group_by")]
    pub group_by: Option<Vec<crate::datadogV1_20270101::model::UserJourneyGroupBy>>,
    /// User Journey Funnel Query Sampling.
    #[serde(rename = "sampling")]
    pub sampling: Option<crate::datadogV1_20270101::model::UserJourneyFunnelQuerySampling>,
    /// Formula User Journey Query Search.
    #[serde(rename = "search")]
    pub search: crate::datadogV1_20270101::model::FormulaUserJourneyQuerySearch,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl UserJourneyFunnelQuery {
    pub fn new(
        compute: crate::datadogV1_20270101::model::UserJourneyFunnelQueryCompute,
        data_source: crate::datadogV1_20270101::model::UserJourneyFunnelQueryDataSource,
        search: crate::datadogV1_20270101::model::FormulaUserJourneyQuerySearch,
    ) -> UserJourneyFunnelQuery {
        UserJourneyFunnelQuery {
            compute,
            data_source,
            exclude_anonymous_traffic: None,
            group_by: None,
            sampling: None,
            search,
            _unparsed: false,
        }
    }

    pub fn exclude_anonymous_traffic(mut self, value: bool) -> Self {
        self.exclude_anonymous_traffic = Some(value);
        self
    }

    pub fn group_by(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::UserJourneyGroupBy>,
    ) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn sampling(
        mut self,
        value: crate::datadogV1_20270101::model::UserJourneyFunnelQuerySampling,
    ) -> Self {
        self.sampling = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for UserJourneyFunnelQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct UserJourneyFunnelQueryVisitor;
        impl<'a> Visitor<'a> for UserJourneyFunnelQueryVisitor {
            type Value = UserJourneyFunnelQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut compute: Option<
                    crate::datadogV1_20270101::model::UserJourneyFunnelQueryCompute,
                > = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::UserJourneyFunnelQueryDataSource,
                > = None;
                let mut exclude_anonymous_traffic: Option<bool> = None;
                let mut group_by: Option<
                    Vec<crate::datadogV1_20270101::model::UserJourneyGroupBy>,
                > = None;
                let mut sampling: Option<
                    crate::datadogV1_20270101::model::UserJourneyFunnelQuerySampling,
                > = None;
                let mut search: Option<
                    crate::datadogV1_20270101::model::FormulaUserJourneyQuerySearch,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "compute" => {
                            compute = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::UserJourneyFunnelQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "exclude_anonymous_traffic" => {
                            if v.is_null() {
                                continue;
                            }
                            exclude_anonymous_traffic =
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
                            if let Some(ref _search) = search {
                                match _search {
                                    crate::datadogV1_20270101::model::FormulaUserJourneyQuerySearch::UnparsedObject(_search) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let compute = compute.ok_or_else(|| M::Error::missing_field("compute"))?;
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let search = search.ok_or_else(|| M::Error::missing_field("search"))?;

                let content = UserJourneyFunnelQuery {
                    compute,
                    data_source,
                    exclude_anonymous_traffic,
                    group_by,
                    sampling,
                    search,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(UserJourneyFunnelQueryVisitor)
    }
}
