// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A SQL query that the source runs on a schedule.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineDatabaseSourceQuery {
    /// How the query runs and where it resumes between executions.
    #[serde(rename = "execution")]
    pub execution: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecution,
    /// Relative path to the `.sql` file that holds the query, resolved under the Worker's configuration directory.
    #[serde(rename = "file_path")]
    pub file_path: String,
    /// The name of the query. Only alphanumeric characters, underscores, and hyphens are allowed.
    #[serde(rename = "name")]
    pub name: String,
    /// A 5-field cron expression (minute hour day month weekday), in UTC, for when to run the query.
    #[serde(rename = "schedule")]
    pub schedule: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineDatabaseSourceQuery {
    pub fn new(
        execution: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecution,
        file_path: String,
        name: String,
        schedule: String,
    ) -> ObservabilityPipelineDatabaseSourceQuery {
        ObservabilityPipelineDatabaseSourceQuery {
            execution,
            file_path,
            name,
            schedule,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for ObservabilityPipelineDatabaseSourceQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineDatabaseSourceQueryVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineDatabaseSourceQueryVisitor {
            type Value = ObservabilityPipelineDatabaseSourceQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut execution: Option<
                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceQueryExecution,
                > = None;
                let mut file_path: Option<String> = None;
                let mut name: Option<String> = None;
                let mut schedule: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "execution" => {
                            execution = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "file_path" => {
                            file_path = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "schedule" => {
                            schedule = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let execution = execution.ok_or_else(|| M::Error::missing_field("execution"))?;
                let file_path = file_path.ok_or_else(|| M::Error::missing_field("file_path"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let schedule = schedule.ok_or_else(|| M::Error::missing_field("schedule"))?;

                let content = ObservabilityPipelineDatabaseSourceQuery {
                    execution,
                    file_path,
                    name,
                    schedule,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineDatabaseSourceQueryVisitor)
    }
}
