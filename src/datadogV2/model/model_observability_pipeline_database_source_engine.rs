// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The database to connect to.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineDatabaseSourceEngine {
    /// How the source authenticates to Microsoft SQL Server. Required when `type` is `mssql`, and not allowed for other engines.
    #[serde(rename = "auth")]
    pub auth: Option<crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuth>,
    /// Name of the environment variable or secret that holds the database connection string. For `mssql`, use an ADO.NET connection string. Defaults to `SOURCE_DATABASE_CONNECTION_STRING`.
    #[serde(rename = "connection_string_key")]
    pub connection_string_key: Option<String>,
    /// The database engine. `mssql` covers Microsoft SQL Server, Azure SQL Database, and Azure SQL Managed Instance, and requires Worker version 2.27 or later.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineDatabaseSourceEngine {
    pub fn new(
        type_: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineType,
    ) -> ObservabilityPipelineDatabaseSourceEngine {
        ObservabilityPipelineDatabaseSourceEngine {
            auth: None,
            connection_string_key: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn auth(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuth,
    ) -> Self {
        self.auth = Some(value);
        self
    }

    pub fn connection_string_key(mut self, value: String) -> Self {
        self.connection_string_key = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineDatabaseSourceEngine {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineDatabaseSourceEngineVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineDatabaseSourceEngineVisitor {
            type Value = ObservabilityPipelineDatabaseSourceEngine;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut auth: Option<
                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuth,
                > = None;
                let mut connection_string_key: Option<String> = None;
                let mut type_: Option<
                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "auth" => {
                            if v.is_null() {
                                continue;
                            }
                            auth = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "connection_string_key" => {
                            if v.is_null() {
                                continue;
                            }
                            connection_string_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineType::UnparsedObject(_type_) => {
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
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = ObservabilityPipelineDatabaseSourceEngine {
                    auth,
                    connection_string_key,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineDatabaseSourceEngineVisitor)
    }
}
