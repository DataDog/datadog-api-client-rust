// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The `database` source runs SQL queries against a MySQL or Microsoft SQL Server database on a schedule and emits each result row as a log event.
/// Queries run in parallel over a connection pool shared by the whole source.
///
/// **Supported pipeline types:** logs
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineDatabaseSource {
    /// The database to connect to.
    #[serde(rename = "engine")]
    pub engine: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngine,
    /// The unique identifier for this component. Used in other parts of the pipeline to reference this component (for example, as the `input` to downstream components).
    #[serde(rename = "id")]
    pub id: String,
    /// Size of the connection pool shared by all queries. Defaults to the number of queries, up to 50. Requires Worker version 2.27 or later.
    #[serde(rename = "max_connections")]
    pub max_connections: Option<i64>,
    /// The queries to run. Query names must be unique within the source. More than one query requires Worker version 2.27 or later.
    #[serde(rename = "queries")]
    pub queries: Vec<crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQuery>,
    /// The source type. Always `database`.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineDatabaseSource {
    pub fn new(
        engine: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngine,
        id: String,
        queries: Vec<crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQuery>,
        type_: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceType,
    ) -> ObservabilityPipelineDatabaseSource {
        ObservabilityPipelineDatabaseSource {
            engine,
            id,
            max_connections: None,
            queries,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn max_connections(mut self, value: i64) -> Self {
        self.max_connections = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineDatabaseSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineDatabaseSourceVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineDatabaseSourceVisitor {
            type Value = ObservabilityPipelineDatabaseSource;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut engine: Option<
                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngine,
                > = None;
                let mut id: Option<String> = None;
                let mut max_connections: Option<i64> = None;
                let mut queries: Option<
                    Vec<crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQuery>,
                > = None;
                let mut type_: Option<
                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "engine" => {
                            engine = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_connections" => {
                            if v.is_null() {
                                continue;
                            }
                            max_connections =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "queries" => {
                            queries = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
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
                let engine = engine.ok_or_else(|| M::Error::missing_field("engine"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let queries = queries.ok_or_else(|| M::Error::missing_field("queries"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = ObservabilityPipelineDatabaseSource {
                    engine,
                    id,
                    max_connections,
                    queries,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineDatabaseSourceVisitor)
    }
}
