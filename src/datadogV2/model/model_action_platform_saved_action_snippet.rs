// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Reusable action configuration.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionPlatformSavedActionSnippet {
    /// Action inputs.
    #[serde(rename = "actionInputs")]
    pub action_inputs: Option<Vec<crate::datadogV2::model::ActionPlatformSavedActionInput>>,
    /// Completion condition and retry strategy.
    #[serde(rename = "completionGate")]
    pub completion_gate: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Connection identifier.
    #[serde(rename = "connectionId")]
    pub connection_id: Option<String>,
    /// Integration enum value.
    #[serde(rename = "connectionIntegration")]
    pub connection_integration: Option<i64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ActionPlatformSavedActionSnippet {
    pub fn new() -> ActionPlatformSavedActionSnippet {
        ActionPlatformSavedActionSnippet {
            action_inputs: None,
            completion_gate: None,
            connection_id: None,
            connection_integration: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn action_inputs(
        mut self,
        value: Vec<crate::datadogV2::model::ActionPlatformSavedActionInput>,
    ) -> Self {
        self.action_inputs = Some(value);
        self
    }

    pub fn completion_gate(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.completion_gate = Some(value);
        self
    }

    pub fn connection_id(mut self, value: String) -> Self {
        self.connection_id = Some(value);
        self
    }

    pub fn connection_integration(mut self, value: i64) -> Self {
        self.connection_integration = Some(value);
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

impl Default for ActionPlatformSavedActionSnippet {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ActionPlatformSavedActionSnippet {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ActionPlatformSavedActionSnippetVisitor;
        impl<'a> Visitor<'a> for ActionPlatformSavedActionSnippetVisitor {
            type Value = ActionPlatformSavedActionSnippet;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action_inputs: Option<
                    Vec<crate::datadogV2::model::ActionPlatformSavedActionInput>,
                > = None;
                let mut completion_gate: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut connection_id: Option<String> = None;
                let mut connection_integration: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "actionInputs" => {
                            if v.is_null() {
                                continue;
                            }
                            action_inputs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "completionGate" => {
                            if v.is_null() {
                                continue;
                            }
                            completion_gate =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "connectionId" => {
                            if v.is_null() {
                                continue;
                            }
                            connection_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "connectionIntegration" => {
                            if v.is_null() {
                                continue;
                            }
                            connection_integration =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ActionPlatformSavedActionSnippet {
                    action_inputs,
                    completion_gate,
                    connection_id,
                    connection_integration,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ActionPlatformSavedActionSnippetVisitor)
    }
}
