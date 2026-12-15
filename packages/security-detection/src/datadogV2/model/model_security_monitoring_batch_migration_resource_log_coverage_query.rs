// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The log counts for one query. A successful count has `from`, `to`, `total_count`, and
/// `siem_count`. A failed count has `error` instead.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringBatchMigrationResourceLogCoverageQuery {
    /// Why the count is missing. `query_failed` means the count query failed.
    #[serde(rename = "error")]
    pub error:
        Option<crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageError>,
    /// The start of the counted time window, in RFC 3339 format.
    #[serde(rename = "from")]
    pub from: Option<chrono::DateTime<chrono::Utc>>,
    /// The log search query that was counted.
    #[serde(rename = "query")]
    pub query: String,
    /// The index of the query in the rule's `queries`.
    #[serde(rename = "rule_query_index")]
    pub rule_query_index: i64,
    /// The name of the query in the rule, or an empty string if it has none.
    #[serde(rename = "rule_query_name")]
    pub rule_query_name: String,
    /// What was counted: `rule_query` for the rule's own query, or `log_source` for one source
    /// it names, counted because the rule query matched nothing.
    #[serde(rename = "scope")]
    pub scope: crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageScope,
    /// The number of those logs that Cloud SIEM analyzed.
    #[serde(rename = "siem_count")]
    pub siem_count: Option<i64>,
    /// The end of the counted time window, in RFC 3339 format.
    #[serde(rename = "to")]
    pub to: Option<chrono::DateTime<chrono::Utc>>,
    /// The number of logs the query matched in the window, across all indexes and Flex storage.
    #[serde(rename = "total_count")]
    pub total_count: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringBatchMigrationResourceLogCoverageQuery {
    pub fn new(
        query: String,
        rule_query_index: i64,
        rule_query_name: String,
        scope: crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageScope,
    ) -> SecurityMonitoringBatchMigrationResourceLogCoverageQuery {
        SecurityMonitoringBatchMigrationResourceLogCoverageQuery {
            error: None,
            from: None,
            query,
            rule_query_index,
            rule_query_name,
            scope,
            siem_count: None,
            to: None,
            total_count: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn error(
        mut self,
        value: crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageError,
    ) -> Self {
        self.error = Some(value);
        self
    }

    pub fn from(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.from = Some(value);
        self
    }

    pub fn siem_count(mut self, value: i64) -> Self {
        self.siem_count = Some(value);
        self
    }

    pub fn to(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.to = Some(value);
        self
    }

    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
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

impl<'de> Deserialize<'de> for SecurityMonitoringBatchMigrationResourceLogCoverageQuery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringBatchMigrationResourceLogCoverageQueryVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringBatchMigrationResourceLogCoverageQueryVisitor {
            type Value = SecurityMonitoringBatchMigrationResourceLogCoverageQuery;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut error: Option<crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageError> = None;
                let mut from: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut query: Option<String> = None;
                let mut rule_query_index: Option<i64> = None;
                let mut rule_query_name: Option<String> = None;
                let mut scope: Option<crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageScope> = None;
                let mut siem_count: Option<i64> = None;
                let mut to: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut total_count: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "error" => {
                            if v.is_null() {
                                continue;
                            }
                            error = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _error) = error {
                                match _error {
                                    crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageError::UnparsedObject(_error) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "from" => {
                            if v.is_null() {
                                continue;
                            }
                            from = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_query_index" => {
                            rule_query_index =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_query_name" => {
                            rule_query_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "scope" => {
                            scope = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _scope) = scope {
                                match _scope {
                                    crate::datadogV2::model::SecurityMonitoringBatchMigrationResourceLogCoverageScope::UnparsedObject(_scope) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "siem_count" => {
                            if v.is_null() {
                                continue;
                            }
                            siem_count = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "to" => {
                            if v.is_null() {
                                continue;
                            }
                            to = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "total_count" => {
                            if v.is_null() {
                                continue;
                            }
                            total_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let rule_query_index =
                    rule_query_index.ok_or_else(|| M::Error::missing_field("rule_query_index"))?;
                let rule_query_name =
                    rule_query_name.ok_or_else(|| M::Error::missing_field("rule_query_name"))?;
                let scope = scope.ok_or_else(|| M::Error::missing_field("scope"))?;

                let content = SecurityMonitoringBatchMigrationResourceLogCoverageQuery {
                    error,
                    from,
                    query,
                    rule_query_index,
                    rule_query_name,
                    scope,
                    siem_count,
                    to,
                    total_count,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer
            .deserialize_any(SecurityMonitoringBatchMigrationResourceLogCoverageQueryVisitor)
    }
}
