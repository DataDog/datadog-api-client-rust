// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The JSON:API attributes for an outcome.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OutcomesBatchResponseAttributes {
    /// Creation time of the rule outcome.
    #[serde(rename = "created_at")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Time of last rule outcome modification. Can be omitted.
    #[serde(rename = "modified_at")]
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Any remarks regarding the scorecard rule's evaluation, and supports HTML hyperlinks.
    #[serde(rename = "remarks")]
    pub remarks: Option<String>,
    /// The unique name for a service in the catalog. Use the `entity` relationship instead.
    #[deprecated]
    #[serde(rename = "service_name")]
    pub service_name: Option<String>,
    /// What wrote the outcome: `dd_evaluator` (a DDSQL rule evaluation), `dd_workflow` (a workflow), `dd_ui`, `dd_sdk` (a Datadog API client), `dd_terraform`, `api`, `user`, or `system`.
    /// On writes, it comes from the `DD-Origin` header when it holds a known value, else from the `User-Agent` header; it defaults to `api`.
    #[serde(rename = "source")]
    pub source: Option<String>,
    /// The state of an outcome. `n/a` means the rule has no data for the entity; it cannot be written.
    #[serde(rename = "state")]
    pub state: Option<crate::datadogV2::model::OutcomeState>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl OutcomesBatchResponseAttributes {
    pub fn new() -> OutcomesBatchResponseAttributes {
        #[allow(deprecated)]
        OutcomesBatchResponseAttributes {
            created_at: None,
            modified_at: None,
            remarks: None,
            service_name: None,
            source: None,
            state: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn created_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn modified_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.modified_at = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn remarks(mut self, value: String) -> Self {
        self.remarks = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn service_name(mut self, value: String) -> Self {
        self.service_name = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn source(mut self, value: String) -> Self {
        self.source = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn state(mut self, value: crate::datadogV2::model::OutcomeState) -> Self {
        self.state = Some(value);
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

impl Default for OutcomesBatchResponseAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for OutcomesBatchResponseAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct OutcomesBatchResponseAttributesVisitor;
        impl<'a> Visitor<'a> for OutcomesBatchResponseAttributesVisitor {
            type Value = OutcomesBatchResponseAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut remarks: Option<String> = None;
                let mut service_name: Option<String> = None;
                let mut source: Option<String> = None;
                let mut state: Option<crate::datadogV2::model::OutcomeState> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "created_at" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            if v.is_null() {
                                continue;
                            }
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "remarks" => {
                            if v.is_null() {
                                continue;
                            }
                            remarks = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "service_name" => {
                            if v.is_null() {
                                continue;
                            }
                            service_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            if v.is_null() {
                                continue;
                            }
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "state" => {
                            if v.is_null() {
                                continue;
                            }
                            state = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _state) = state {
                                match _state {
                                    crate::datadogV2::model::OutcomeState::UnparsedObject(
                                        _state,
                                    ) => {
                                        _unparsed = true;
                                    }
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

                #[allow(deprecated)]
                let content = OutcomesBatchResponseAttributes {
                    created_at,
                    modified_at,
                    remarks,
                    service_name,
                    source,
                    state,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(OutcomesBatchResponseAttributesVisitor)
    }
}
