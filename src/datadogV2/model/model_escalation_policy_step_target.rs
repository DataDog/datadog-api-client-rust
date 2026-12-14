// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Defines a single escalation target within a step for an escalation policy creation or update request. Contains `id`, `type`, and optional `config`. For preview agent targets, `id` can be omitted; the server generates an identifier. Agent targets are in preview and are subject to change. Contact [Datadog Support](<https://docs.datadoghq.com/help/>) for access.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EscalationPolicyStepTarget {
    /// Configuration for an escalation target, such as schedule position.
    #[serde(rename = "config")]
    pub config: Option<crate::datadogV2::model::EscalationPolicyStepTargetConfig>,
    /// Specifies the unique identifier for this target.
    #[serde(rename = "id")]
    pub id: Option<String>,
    /// Specifies the type of escalation target: `users`, `schedules`, `teams`, or `agent`. The `agent` target is in preview and is subject to change. Contact [Datadog Support](<https://docs.datadoghq.com/help/>) for access. An agent must be the only target in the first step and must be followed by a human escalation step.
    #[serde(rename = "type")]
    pub type_: Option<crate::datadogV2::model::EscalationPolicyStepTargetType>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EscalationPolicyStepTarget {
    pub fn new() -> EscalationPolicyStepTarget {
        EscalationPolicyStepTarget {
            config: None,
            id: None,
            type_: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn config(
        mut self,
        value: crate::datadogV2::model::EscalationPolicyStepTargetConfig,
    ) -> Self {
        self.config = Some(value);
        self
    }

    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }

    pub fn type_(mut self, value: crate::datadogV2::model::EscalationPolicyStepTargetType) -> Self {
        self.type_ = Some(value);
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

impl Default for EscalationPolicyStepTarget {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for EscalationPolicyStepTarget {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EscalationPolicyStepTargetVisitor;
        impl<'a> Visitor<'a> for EscalationPolicyStepTargetVisitor {
            type Value = EscalationPolicyStepTarget;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut config: Option<crate::datadogV2::model::EscalationPolicyStepTargetConfig> =
                    None;
                let mut id: Option<String> = None;
                let mut type_: Option<crate::datadogV2::model::EscalationPolicyStepTargetType> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "config" => {
                            if v.is_null() {
                                continue;
                            }
                            config = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            if v.is_null() {
                                continue;
                            }
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            if v.is_null() {
                                continue;
                            }
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::EscalationPolicyStepTargetType::UnparsedObject(_type_) => {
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

                let content = EscalationPolicyStepTarget {
                    config,
                    id,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EscalationPolicyStepTargetVisitor)
    }
}
