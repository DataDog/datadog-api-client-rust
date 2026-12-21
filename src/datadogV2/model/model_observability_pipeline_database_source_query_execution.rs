// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// How the query runs and where it resumes between executions.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineDatabaseSourceQueryExecution {
    /// Column used to track new rows, such as an auto-incrementing ID or a timestamp. Required when `mode` is `incremental`.
    /// Sort rows by this column in the direction of the comparison: `>` or `>=` with `ORDER BY <column>`, `<` or `<=` with `ORDER BY <column> DESC`.
    #[serde(rename = "column")]
    pub column: Option<String>,
    /// The execution mode.
    /// - `batch`: Runs the same query on each execution and returns all results. Ignores end-to-end acknowledgments.
    /// - `incremental`: Runs a parameterized query that returns only rows past a stored checkpoint. The query must include a placeholder for the checkpoint value (`?` for MySQL, `@P1` for Microsoft SQL Server) and an `ORDER BY` clause on `column`.
    #[serde(rename = "mode")]
    pub mode: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecutionMode,
    /// Checkpoint value to start querying from when no checkpoint is stored. Required when `mode` is `incremental`. Changing `start_value` or `column` discards the stored checkpoint.
    #[serde(rename = "start_value")]
    pub start_value: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineDatabaseSourceQueryExecution {
    pub fn new(
        mode: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecutionMode,
    ) -> ObservabilityPipelineDatabaseSourceQueryExecution {
        ObservabilityPipelineDatabaseSourceQueryExecution {
            column: None,
            mode,
            start_value: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn column(mut self, value: String) -> Self {
        self.column = Some(value);
        self
    }

    pub fn start_value(mut self, value: String) -> Self {
        self.start_value = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineDatabaseSourceQueryExecution {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineDatabaseSourceQueryExecutionVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineDatabaseSourceQueryExecutionVisitor {
            type Value = ObservabilityPipelineDatabaseSourceQueryExecution;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut column: Option<String> = None;
                let mut mode: Option<
                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecutionMode,
                > = None;
                let mut start_value: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "column" => {
                            if v.is_null() {
                                continue;
                            }
                            column = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "mode" => {
                            mode = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _mode) = mode {
                                match _mode {
                                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecutionMode::UnparsedObject(_mode) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "start_value" => {
                            if v.is_null() {
                                continue;
                            }
                            start_value =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let mode = mode.ok_or_else(|| M::Error::missing_field("mode"))?;

                let content = ObservabilityPipelineDatabaseSourceQueryExecution {
                    column,
                    mode,
                    start_value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineDatabaseSourceQueryExecutionVisitor)
    }
}
