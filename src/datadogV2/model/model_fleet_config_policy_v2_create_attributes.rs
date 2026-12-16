// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for creating a configuration policy.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FleetConfigPolicyV2CreateAttributes {
    /// JSON string encoding a non-empty array of installer file operations (`delete`,
    /// `merge-patch` with an object `patch`, or `jq` with an object `arguments` and a
    /// canonical add-tag, delete-tag, or replace-tag `transform`). Plain text secrets marked by
    /// the configuration schema are extracted into `SEC[uuid]` references; external `ENC[...]`
    /// handles are preserved. Customer-supplied `SEC[...]` references and `RES[...]` restore
    /// placeholders are rejected with `400`.
    #[serde(rename = "config_operations")]
    pub config_operations: String,
    /// Optional policy description. Defaults to an empty string when omitted.
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Non-empty, non-whitespace human-readable name for the configuration policy.
    #[serde(rename = "name")]
    pub name: String,
    /// Fleet host filter query. An omitted or empty query matches all hosts.
    #[serde(rename = "query")]
    pub query: Option<String>,
    /// Lifecycle status of a configuration policy.
    #[serde(rename = "status")]
    pub status: Option<crate::datadogV2::model::FleetConfigPolicyV2Status>,
    /// Policy metadata tags, separate from agent configuration tags. Omitted or `null` values
    /// become an empty array.
    #[serde(rename = "tags", default, with = "::serde_with::rust::double_option")]
    pub tags: Option<Option<Vec<String>>>,
    /// APM packages with names starting with the case-sensitive prefix `datadog-apm`. Omitted
    /// or `null` values become an empty array. Non-injector packages require a version
    /// available in the organization's catalog; library major/minor aliases are preserved.
    /// Explicit `datadog-apm-inject` entries are stripped, and the latest available injector is
    /// selected automatically when an APM library is present.
    #[serde(
        rename = "target_packages",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub target_packages:
        Option<Option<Vec<crate::datadogV2::model::FleetConfigPolicyV2TargetPackage>>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FleetConfigPolicyV2CreateAttributes {
    pub fn new(config_operations: String, name: String) -> FleetConfigPolicyV2CreateAttributes {
        FleetConfigPolicyV2CreateAttributes {
            config_operations,
            description: None,
            name,
            query: None,
            status: None,
            tags: None,
            target_packages: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn query(mut self, value: String) -> Self {
        self.query = Some(value);
        self
    }

    pub fn status(mut self, value: crate::datadogV2::model::FleetConfigPolicyV2Status) -> Self {
        self.status = Some(value);
        self
    }

    pub fn tags(mut self, value: Option<Vec<String>>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn target_packages(
        mut self,
        value: Option<Vec<crate::datadogV2::model::FleetConfigPolicyV2TargetPackage>>,
    ) -> Self {
        self.target_packages = Some(value);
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

impl<'de> Deserialize<'de> for FleetConfigPolicyV2CreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FleetConfigPolicyV2CreateAttributesVisitor;
        impl<'a> Visitor<'a> for FleetConfigPolicyV2CreateAttributesVisitor {
            type Value = FleetConfigPolicyV2CreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut config_operations: Option<String> = None;
                let mut description: Option<String> = None;
                let mut name: Option<String> = None;
                let mut query: Option<String> = None;
                let mut status: Option<crate::datadogV2::model::FleetConfigPolicyV2Status> = None;
                let mut tags: Option<Option<Vec<String>>> = None;
                let mut target_packages: Option<
                    Option<Vec<crate::datadogV2::model::FleetConfigPolicyV2TargetPackage>>,
                > = None;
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
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            if v.is_null() {
                                continue;
                            }
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let config_operations = config_operations
                    .ok_or_else(|| M::Error::missing_field("config_operations"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = FleetConfigPolicyV2CreateAttributes {
                    config_operations,
                    description,
                    name,
                    query,
                    status,
                    tags,
                    target_packages,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FleetConfigPolicyV2CreateAttributesVisitor)
    }
}
