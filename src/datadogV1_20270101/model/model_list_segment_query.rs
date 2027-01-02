// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// List segment queries will be converted to either a ListFilteredQuery or a ListAugmentedQuery based on the segment query definition fetched using the segment id
/// This conversion happens right before fetching the query results
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ListSegmentQuery {
    /// Query the events platform for a list of events - also supports optional aggregations
    #[serde(rename = "base_query")]
    pub base_query: crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
    /// Used to support view-in-context on the events stream
    #[serde(rename = "context")]
    pub context: Option<crate::datadogV1_20270101::model::EventsContext>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::ListSegmentQueryDataSource,
    /// Name.
    #[serde(rename = "name")]
    pub name: String,
    /// Reference to a Product Analytics segment by ID.
    #[serde(rename = "segment_query")]
    pub segment_query: crate::datadogV1_20270101::model::SegmentQueryRef,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ListSegmentQuery {
    pub fn new(
        base_query: crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
        data_source: crate::datadogV1_20270101::model::ListSegmentQueryDataSource,
        name: String,
        segment_query: crate::datadogV1_20270101::model::SegmentQueryRef,
    ) -> ListSegmentQuery {
        ListSegmentQuery {
            base_query,
            context: None,
            data_source,
            name,
            segment_query,
            _unparsed: false,
        }
    }

    pub fn context(mut self, value: crate::datadogV1_20270101::model::EventsContext) -> Self {
        self.context = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for ListSegmentQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ListSegmentQueryVisitor;
        impl<'a> Visitor<'a> for ListSegmentQueryVisitor {
            type Value = ListSegmentQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut base_query: Option<
                    crate::datadogV1_20270101::model::CompositeEventsPlatformQuery,
                > = None;
                let mut context: Option<crate::datadogV1_20270101::model::EventsContext> = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::ListSegmentQueryDataSource,
                > = None;
                let mut name: Option<String> = None;
                let mut segment_query: Option<crate::datadogV1_20270101::model::SegmentQueryRef> =
                    None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "base_query" => {
                            base_query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "context" => {
                            if v.is_null() {
                                continue;
                            }
                            context = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::ListSegmentQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "segment_query" => {
                            segment_query =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let base_query = base_query.ok_or_else(|| M::Error::missing_field("base_query"))?;
                let data_source =
                    data_source.ok_or_else(|| M::Error::missing_field("data_source"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let segment_query =
                    segment_query.ok_or_else(|| M::Error::missing_field("segment_query"))?;

                let content = ListSegmentQuery {
                    base_query,
                    context,
                    data_source,
                    name,
                    segment_query,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ListSegmentQueryVisitor)
    }
}
