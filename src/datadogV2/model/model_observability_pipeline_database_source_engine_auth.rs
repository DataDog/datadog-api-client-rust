// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// How the source authenticates to Microsoft SQL Server. Required when `type` is `mssql`, and not allowed for other engines.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineDatabaseSourceEngineAuth {
    /// Azure credential used to get Microsoft Entra ID tokens. Required when `strategy` is `entra_id`, and not allowed when `strategy` is `sql`. The `azure_credential_kind` field selects the credential type.
    #[serde(rename = "credential")]
    pub credential:
        Option<crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthCredential>,
    /// The authentication strategy.
    /// - `sql`: SQL Server authentication, with `User ID` and `Password` in the connection string.
    /// - `entra_id`: Microsoft Entra ID authentication with `credential`. The connection string must not contain `User ID` or `Password`.
    #[serde(rename = "strategy")]
    pub strategy: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthStrategy,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineDatabaseSourceEngineAuth {
    pub fn new(
        strategy: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthStrategy,
    ) -> ObservabilityPipelineDatabaseSourceEngineAuth {
        ObservabilityPipelineDatabaseSourceEngineAuth {
            credential: None,
            strategy,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn credential(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthCredential,
    ) -> Self {
        self.credential = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineDatabaseSourceEngineAuth {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineDatabaseSourceEngineAuthVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineDatabaseSourceEngineAuthVisitor {
            type Value = ObservabilityPipelineDatabaseSourceEngineAuth;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut credential: Option<crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthCredential> = None;
                let mut strategy: Option<
                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthStrategy,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "credential" => {
                            if v.is_null() {
                                continue;
                            }
                            credential = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _credential) = credential {
                                match _credential {
                                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthCredential::UnparsedObject(_credential) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "strategy" => {
                            strategy = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _strategy) = strategy {
                                match _strategy {
                                    crate::datadogV2::model::ObservabilityPipelineDatabaseSourceEngineAuthStrategy::UnparsedObject(_strategy) => {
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
                let strategy = strategy.ok_or_else(|| M::Error::missing_field("strategy"))?;

                let content = ObservabilityPipelineDatabaseSourceEngineAuth {
                    credential,
                    strategy,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineDatabaseSourceEngineAuthVisitor)
    }
}
