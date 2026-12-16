// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a Fleet Automation configuration policy returned on read.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FleetConfigPolicyV2Attributes {
    /// JSON-encoded array of installer file operations. Extracted secrets are represented as
    /// `SEC[uuid]` references, never plain text.
    #[serde(rename = "config_operations")]
    pub config_operations: String,
    /// Unix timestamp in seconds when the configuration policy was created.
    #[serde(rename = "created_at_unix")]
    pub created_at_unix: Option<i64>,
    /// Handle of the authenticated user or service account that created the configuration policy.
    #[serde(rename = "created_by")]
    pub created_by: Option<String>,
    /// Description of the configuration policy.
    #[serde(rename = "description")]
    pub description: String,
    /// Summary of the latest reconciliation job for the configuration policy, or `null` if none
    /// has run.
    #[serialize_always]
    #[serde(rename = "latest_reconciliation")]
    pub latest_reconciliation:
        Option<crate::datadogV2::model::FleetConfigPolicyV2ReconciliationSummary>,
    /// Human-readable name of the configuration policy.
    #[serde(rename = "name")]
    pub name: String,
    /// Fleet host filter query. An empty string matches all hosts.
    #[serde(rename = "query")]
    pub query: String,
    /// Lifecycle status of a configuration policy.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::FleetConfigPolicyV2Status,
    /// Policy metadata tags, separate from agent configuration tags.
    #[serde(rename = "tags")]
    pub tags: Vec<String>,
    /// Prepared APM packages managed by the configuration policy.
    #[serde(rename = "target_packages")]
    pub target_packages: Vec<crate::datadogV2::model::FleetConfigPolicyV2TargetPackage>,
    /// Unix timestamp in seconds when the configuration policy was last updated.
    #[serde(rename = "updated_at_unix")]
    pub updated_at_unix: Option<i64>,
    /// Handle of the authenticated user or service account that last updated the configuration policy.
    #[serde(rename = "updated_by")]
    pub updated_by: Option<String>,
    /// Server-owned version, starting at 1 and incremented on each replacement.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FleetConfigPolicyV2Attributes {
    pub fn new(
        config_operations: String,
        description: String,
        latest_reconciliation: Option<
            crate::datadogV2::model::FleetConfigPolicyV2ReconciliationSummary,
        >,
        name: String,
        query: String,
        status: crate::datadogV2::model::FleetConfigPolicyV2Status,
        tags: Vec<String>,
        target_packages: Vec<crate::datadogV2::model::FleetConfigPolicyV2TargetPackage>,
        version: i64,
    ) -> FleetConfigPolicyV2Attributes {
        FleetConfigPolicyV2Attributes {
            config_operations,
            created_at_unix: None,
            created_by: None,
            description,
            latest_reconciliation,
            name,
            query,
            status,
            tags,
            target_packages,
            updated_at_unix: None,
            updated_by: None,
            version,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn created_at_unix(mut self, value: i64) -> Self {
        self.created_at_unix = Some(value);
        self
    }

    pub fn created_by(mut self, value: String) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn updated_at_unix(mut self, value: i64) -> Self {
        self.updated_at_unix = Some(value);
        self
    }

    pub fn updated_by(mut self, value: String) -> Self {
        self.updated_by = Some(value);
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

impl<'de> Deserialize<'de> for FleetConfigPolicyV2Attributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FleetConfigPolicyV2AttributesVisitor;
        impl<'a> Visitor<'a> for FleetConfigPolicyV2AttributesVisitor {
            type Value = FleetConfigPolicyV2Attributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut config_operations: Option<String> = None;
                let mut created_at_unix: Option<i64> = None;
                let mut created_by: Option<String> = None;
                let mut description: Option<String> = None;
                let mut latest_reconciliation: Option<
                    Option<crate::datadogV2::model::FleetConfigPolicyV2ReconciliationSummary>,
                > = None;
                let mut name: Option<String> = None;
                let mut query: Option<String> = None;
                let mut status: Option<crate::datadogV2::model::FleetConfigPolicyV2Status> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut target_packages: Option<
                    Vec<crate::datadogV2::model::FleetConfigPolicyV2TargetPackage>,
                > = None;
                let mut updated_at_unix: Option<i64> = None;
                let mut updated_by: Option<String> = None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "config_operations" => {
                            config_operations =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at_unix" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at_unix =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            if v.is_null() {
                                continue;
                            }
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "latest_reconciliation" => {
                            latest_reconciliation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::FleetConfigPolicyV2Status::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "target_packages" => {
                            target_packages =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at_unix" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_at_unix =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            if v.is_null() {
                                continue;
                            }
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let config_operations = config_operations
                    .ok_or_else(|| M::Error::missing_field("config_operations"))?;
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let latest_reconciliation = latest_reconciliation
                    .ok_or_else(|| M::Error::missing_field("latest_reconciliation"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;
                let target_packages =
                    target_packages.ok_or_else(|| M::Error::missing_field("target_packages"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = FleetConfigPolicyV2Attributes {
                    config_operations,
                    created_at_unix,
                    created_by,
                    description,
                    latest_reconciliation,
                    name,
                    query,
                    status,
                    tags,
                    target_packages,
                    updated_at_unix,
                    updated_by,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FleetConfigPolicyV2AttributesVisitor)
    }
}
