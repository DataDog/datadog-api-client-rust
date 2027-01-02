// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Query for a list stream of DORA data (deployments or pull requests), used by
/// the DORA list-stream dashboard widget.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DoraListStreamQuery {
    /// Source organization UUIDs for cross-organization queries.
    #[serde(rename = "cross_org_uuids")]
    pub cross_org_uuids: Option<Vec<String>>,
    /// Data source for the query.
    #[serde(rename = "data_source")]
    pub data_source: crate::datadogV1_20270101::model::DoraListStreamQueryDataSource,
    /// Which DORA dataset the widget lists. The list-stream widget uses a single
    /// index: `deployment` for a deployments list or `pull_request` for a pull
    /// requests list.
    #[serde(rename = "indexes")]
    pub indexes: Vec<crate::datadogV1_20270101::model::DoraIndexes>,
    /// Search query filtering the DORA results, written in the DORA explorer
    /// search syntax (the same syntax as the DORA search bar).
    #[serde(rename = "query_string")]
    pub query_string: String,
    /// List Stream Sort.
    #[serde(rename = "sort")]
    pub sort: Option<crate::datadogV1_20270101::model::ListStreamSort>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl DoraListStreamQuery {
    pub fn new(
        data_source: crate::datadogV1_20270101::model::DoraListStreamQueryDataSource,
        indexes: Vec<crate::datadogV1_20270101::model::DoraIndexes>,
        query_string: String,
    ) -> DoraListStreamQuery {
        DoraListStreamQuery {
            cross_org_uuids: None,
            data_source,
            indexes,
            query_string,
            sort: None,
            _unparsed: false,
        }
    }

    pub fn cross_org_uuids(mut self, value: Vec<String>) -> Self {
        self.cross_org_uuids = Some(value);
        self
    }

    pub fn sort(mut self, value: crate::datadogV1_20270101::model::ListStreamSort) -> Self {
        self.sort = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for DoraListStreamQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct DoraListStreamQueryVisitor;
        impl<'a> Visitor<'a> for DoraListStreamQueryVisitor {
            type Value = DoraListStreamQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cross_org_uuids: Option<Vec<String>> = None;
                let mut data_source: Option<
                    crate::datadogV1_20270101::model::DoraListStreamQueryDataSource,
                > = None;
                let mut indexes: Option<Vec<crate::datadogV1_20270101::model::DoraIndexes>> = None;
                let mut query_string: Option<String> = None;
                let mut sort: Option<crate::datadogV1_20270101::model::ListStreamSort> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cross_org_uuids" => {
                            if v.is_null() {
                                continue;
                            }
                            cross_org_uuids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "data_source" => {
                            data_source =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_source) = data_source {
                                match _data_source {
                                    crate::datadogV1_20270101::model::DoraListStreamQueryDataSource::UnparsedObject(_data_source) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "indexes" => {
                            indexes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query_string" => {
                            query_string =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sort" => {
                            if v.is_null() {
                                continue;
                            }
                            sort = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let indexes = indexes.ok_or_else(|| M::Error::missing_field("indexes"))?;
                let query_string =
                    query_string.ok_or_else(|| M::Error::missing_field("query_string"))?;

                let content = DoraListStreamQuery {
                    cross_org_uuids,
                    data_source,
                    indexes,
                    query_string,
                    sort,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(DoraListStreamQueryVisitor)
    }
}
