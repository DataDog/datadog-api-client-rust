// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes used to create an AI Gateway model group.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayModelGroupCreateAttributes {
    /// Whether fast mode is allowed for models and routing rules in the group.
    #[serde(rename = "allow_fast_mode")]
    pub allow_fast_mode: Option<bool>,
    /// Optional initial model-group access bindings.
    #[serde(rename = "bindings")]
    pub bindings: Option<Vec<crate::datadogV2::model::AiGatewayModelGroupBinding>>,
    /// Optional time when the model group stops granting access, for a time-limited trial. Must be in the
    /// future. Stored in UTC at whole-second precision. Omit for a model group that never expires.
    #[serde(rename = "expires_at")]
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Maximum reasoning level permitted by a model group.
    #[serde(rename = "max_reasoning_level")]
    pub max_reasoning_level: Option<crate::datadogV2::model::AiGatewayMaxReasoningLevel>,
    /// Model catalog IDs to select. New selections require provider View.
    #[serde(rename = "model_ids")]
    pub model_ids: Option<Vec<i64>>,
    /// Human-readable resource name.
    #[serde(rename = "name")]
    pub name: String,
    /// Explicit provider selections, including current and future models. Replaces visible selections and preserves saved hidden selections. Omit to preserve the complete selection; an empty array clears only visible selections. Null is invalid. New selections require provider View.
    #[serde(rename = "provider_ids")]
    pub provider_ids: Option<Vec<i64>>,
    /// Organization-unique routing rule slugs, such as coding-route.
    #[serde(rename = "routing_rule_slugs")]
    pub routing_rule_slugs: Option<Vec<String>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayModelGroupCreateAttributes {
    pub fn new(name: String) -> AiGatewayModelGroupCreateAttributes {
        AiGatewayModelGroupCreateAttributes {
            allow_fast_mode: None,
            bindings: None,
            expires_at: None,
            max_reasoning_level: None,
            model_ids: None,
            name,
            provider_ids: None,
            routing_rule_slugs: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn allow_fast_mode(mut self, value: bool) -> Self {
        self.allow_fast_mode = Some(value);
        self
    }

    pub fn bindings(
        mut self,
        value: Vec<crate::datadogV2::model::AiGatewayModelGroupBinding>,
    ) -> Self {
        self.bindings = Some(value);
        self
    }

    pub fn expires_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn max_reasoning_level(
        mut self,
        value: crate::datadogV2::model::AiGatewayMaxReasoningLevel,
    ) -> Self {
        self.max_reasoning_level = Some(value);
        self
    }

    pub fn model_ids(mut self, value: Vec<i64>) -> Self {
        self.model_ids = Some(value);
        self
    }

    pub fn provider_ids(mut self, value: Vec<i64>) -> Self {
        self.provider_ids = Some(value);
        self
    }

    pub fn routing_rule_slugs(mut self, value: Vec<String>) -> Self {
        self.routing_rule_slugs = Some(value);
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

impl<'de> Deserialize<'de> for AiGatewayModelGroupCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayModelGroupCreateAttributesVisitor;
        impl<'a> Visitor<'a> for AiGatewayModelGroupCreateAttributesVisitor {
            type Value = AiGatewayModelGroupCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut allow_fast_mode: Option<bool> = None;
                let mut bindings: Option<Vec<crate::datadogV2::model::AiGatewayModelGroupBinding>> =
                    None;
                let mut expires_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut max_reasoning_level: Option<
                    crate::datadogV2::model::AiGatewayMaxReasoningLevel,
                > = None;
                let mut model_ids: Option<Vec<i64>> = None;
                let mut name: Option<String> = None;
                let mut provider_ids: Option<Vec<i64>> = None;
                let mut routing_rule_slugs: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "allow_fast_mode" => {
                            if v.is_null() {
                                continue;
                            }
                            allow_fast_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "bindings" => {
                            if v.is_null() {
                                continue;
                            }
                            bindings = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expires_at" => {
                            if v.is_null() {
                                continue;
                            }
                            expires_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_reasoning_level" => {
                            if v.is_null() {
                                continue;
                            }
                            max_reasoning_level =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _max_reasoning_level) = max_reasoning_level {
                                match _max_reasoning_level {
                                    crate::datadogV2::model::AiGatewayMaxReasoningLevel::UnparsedObject(_max_reasoning_level) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "model_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            model_ids = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provider_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            provider_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "routing_rule_slugs" => {
                            if v.is_null() {
                                continue;
                            }
                            routing_rule_slugs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = AiGatewayModelGroupCreateAttributes {
                    allow_fast_mode,
                    bindings,
                    expires_at,
                    max_reasoning_level,
                    model_ids,
                    name,
                    provider_ids,
                    routing_rule_slugs,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayModelGroupCreateAttributesVisitor)
    }
}
