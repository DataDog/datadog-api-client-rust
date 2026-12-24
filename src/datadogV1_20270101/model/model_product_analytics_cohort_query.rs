// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Product Analytics Cohort Query.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProductAnalyticsCohortQuery {
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::ProductAnalyticsCohortQueryDataSource,
    /// Determine which numeric value to display
    /// Absolute: the raw count of sessions as an integer
    /// Percentage: The fraction of sessions relative to the first window in a cohort
    #[serde(rename = "display_mode")]
    pub display_mode: crate::datadogV1_20270101::model::DisplayMode,
    /// Inclusion search.
    #[serde(rename = "inclusion_search")]
    pub inclusion_search: String,
    /// Return search.
    #[serde(rename = "return_search")]
    pub return_search: String,
    /// Segment id.
    #[serde(rename = "segment_id")]
    pub segment_id: Option<String>,
    /// Alignment behavior by window type:
    /// - month is calendar aligned (months are not uniformly sized due to leap years, February, etc)
    /// - week is calendar aligned (starts on Monday), rather than using the same weekday as today
    /// - days are calculated relative to midnight
    #[serde(rename = "window_size")]
    pub window_size: crate::datadogV1_20270101::model::CohortWindowSize,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ProductAnalyticsCohortQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::ProductAnalyticsCohortQueryDataSource,
        display_mode: crate::datadogV1_20270101::model::DisplayMode,
        inclusion_search: String,
        return_search: String,
        window_size: crate::datadogV1_20270101::model::CohortWindowSize,
    ) -> ProductAnalyticsCohortQuery {
        ProductAnalyticsCohortQuery {
            data_source,
            display_mode,
            inclusion_search,
            return_search,
            segment_id: None,
            window_size,
            _unparsed: false,
        }
    }

    pub fn segment_id(mut self, value: String) -> Self {
        self.segment_id = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for ProductAnalyticsCohortQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ProductAnalyticsCohortQueryVisitor;
        impl<'a> Visitor<'a> for ProductAnalyticsCohortQueryVisitor {
            type Value = ProductAnalyticsCohortQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::ProductAnalyticsCohortQueryDataSource,
                > = None;
                let mut display_mode: Option<crate::datadogV1_20270101::model::DisplayMode> = None;
                let mut inclusion_search: Option<String> = None;
                let mut return_search: Option<String> = None;
                let mut segment_id: Option<String> = None;
                let mut window_size: Option<crate::datadogV1_20270101::model::CohortWindowSize> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::ProductAnalyticsCohortQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "display_mode" => {
                            display_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _display_mode) = display_mode {
                                match _display_mode {
                                    crate::datadogV1_20270101::model::DisplayMode::UnparsedObject(_display_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "inclusion_search" => {
                            inclusion_search =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "return_search" => {
                            return_search =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "segment_id" => {
                            if v.is_null() {
                                continue;
                            }
                            segment_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "window_size" => {
                            window_size =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _window_size) = window_size {
                                match _window_size {
                                    crate::datadogV1_20270101::model::CohortWindowSize::UnparsedObject(_window_size) => {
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
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let display_mode =
                    display_mode.ok_or_else(|| M::Error::missing_field("display_mode"))?;
                let inclusion_search =
                    inclusion_search.ok_or_else(|| M::Error::missing_field("inclusion_search"))?;
                let return_search =
                    return_search.ok_or_else(|| M::Error::missing_field("return_search"))?;
                let window_size =
                    window_size.ok_or_else(|| M::Error::missing_field("window_size"))?;

                let content = ProductAnalyticsCohortQuery {
                    data_source,
                    display_mode,
                    inclusion_search,
                    return_search,
                    segment_id,
                    window_size,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ProductAnalyticsCohortQueryVisitor)
    }
}
