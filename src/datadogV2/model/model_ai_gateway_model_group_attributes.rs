// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Complete AI Gateway model group configuration.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayModelGroupAttributes {
    /// Whether fast mode is allowed for models and routing rules in the group.
    #[serde(rename = "allow_fast_mode")]
    pub allow_fast_mode: bool,
    /// Time when the resource was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Whether `expires_at` has passed. An expired model group grants no access until its expiry is moved or
    /// removed; its members fall back to their other model groups or the default model group.
    #[serde(rename = "expired")]
    pub expired: Option<bool>,
    /// Time when the model group stops granting access, for a time-limited trial. Null means the model group never
    /// expires. Always null for the default model group.
    #[serde(
        rename = "expires_at",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// Maximum reasoning level permitted by a model group.
    #[serialize_always]
    #[serde(rename = "max_reasoning_level")]
    pub max_reasoning_level: Option<crate::datadogV2::model::AiGatewayNullableMaxReasoningLevel>,
    /// Saved model catalog IDs whose providers the caller can view. Hidden identities are omitted. The
    /// `models_restricted` field indicates hidden membership.
    #[serde(rename = "model_ids")]
    pub model_ids: Vec<i64>,
    /// Metadata for saved model selections whose providers the caller can view. Hidden model identities and metadata are omitted.
    #[serde(rename = "models")]
    pub models: Vec<crate::datadogV2::model::AiGatewayModelGroupModel>,
    /// Whether some saved models are hidden from the caller. Hidden identities, names, and counts are omitted. Editing visible selections preserves hidden memberships.
    #[serde(rename = "models_restricted")]
    pub models_restricted: Option<bool>,
    /// Human-readable resource name.
    #[serde(rename = "name")]
    pub name: String,
    /// Explicitly selected provider IDs the caller can view. Hidden identities are omitted. The
    /// `providers_restricted` field indicates hidden membership.
    #[serde(rename = "provider_ids")]
    pub provider_ids: Vec<i64>,
    /// Viewable explicitly selected providers, separate from individually selected models. Hidden provider identities and metadata are omitted.
    #[serde(rename = "providers")]
    pub providers: Vec<crate::datadogV2::model::AiGatewayModelGroupProvider>,
    /// Whether some saved providers are hidden from the caller. Hidden identities, names, and counts are omitted. Editing visible selections preserves hidden memberships.
    #[serde(rename = "providers_restricted")]
    pub providers_restricted: Option<bool>,
    /// Revision of the organization-wide policy. Present for the default model group and absent for named policies.
    #[serde(rename = "revision")]
    pub revision: Option<i64>,
    #[serde(rename = "routing_rules")]
    pub routing_rules: Vec<crate::datadogV2::model::AiGatewayModelGroupRoutingRule>,
    /// Whether some saved routes are hidden from the caller. Omit routing_rule_slugs to preserve all memberships; replacing the visible selection also preserves saved hidden memberships.
    #[serde(rename = "routing_rules_restricted")]
    pub routing_rules_restricted: Option<bool>,
    /// Time when the resource was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayModelGroupAttributes {
    pub fn new(
        allow_fast_mode: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        max_reasoning_level: Option<crate::datadogV2::model::AiGatewayNullableMaxReasoningLevel>,
        model_ids: Vec<i64>,
        models: Vec<crate::datadogV2::model::AiGatewayModelGroupModel>,
        name: String,
        provider_ids: Vec<i64>,
        providers: Vec<crate::datadogV2::model::AiGatewayModelGroupProvider>,
        routing_rules: Vec<crate::datadogV2::model::AiGatewayModelGroupRoutingRule>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> AiGatewayModelGroupAttributes {
        AiGatewayModelGroupAttributes {
            allow_fast_mode,
            created_at,
            expired: None,
            expires_at: None,
            max_reasoning_level,
            model_ids,
            models,
            models_restricted: None,
            name,
            provider_ids,
            providers,
            providers_restricted: None,
            revision: None,
            routing_rules,
            routing_rules_restricted: None,
            updated_at,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn expired(mut self, value: bool) -> Self {
        self.expired = Some(value);
        self
    }

    pub fn expires_at(mut self, value: Option<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn models_restricted(mut self, value: bool) -> Self {
        self.models_restricted = Some(value);
        self
    }

    pub fn providers_restricted(mut self, value: bool) -> Self {
        self.providers_restricted = Some(value);
        self
    }

    pub fn revision(mut self, value: i64) -> Self {
        self.revision = Some(value);
        self
    }

    pub fn routing_rules_restricted(mut self, value: bool) -> Self {
        self.routing_rules_restricted = Some(value);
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

impl<'de> Deserialize<'de> for AiGatewayModelGroupAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayModelGroupAttributesVisitor;
        impl<'a> Visitor<'a> for AiGatewayModelGroupAttributesVisitor {
            type Value = AiGatewayModelGroupAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut allow_fast_mode: Option<bool> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut expired: Option<bool> = None;
                let mut expires_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut max_reasoning_level: Option<
                    Option<crate::datadogV2::model::AiGatewayNullableMaxReasoningLevel>,
                > = None;
                let mut model_ids: Option<Vec<i64>> = None;
                let mut models: Option<Vec<crate::datadogV2::model::AiGatewayModelGroupModel>> =
                    None;
                let mut models_restricted: Option<bool> = None;
                let mut name: Option<String> = None;
                let mut provider_ids: Option<Vec<i64>> = None;
                let mut providers: Option<
                    Vec<crate::datadogV2::model::AiGatewayModelGroupProvider>,
                > = None;
                let mut providers_restricted: Option<bool> = None;
                let mut revision: Option<i64> = None;
                let mut routing_rules: Option<
                    Vec<crate::datadogV2::model::AiGatewayModelGroupRoutingRule>,
                > = None;
                let mut routing_rules_restricted: Option<bool> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "allow_fast_mode" => {
                            allow_fast_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expired" => {
                            if v.is_null() {
                                continue;
                            }
                            expired = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expires_at" => {
                            expires_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_reasoning_level" => {
                            max_reasoning_level =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _max_reasoning_level) = max_reasoning_level {
                                match _max_reasoning_level {
                                    Some(crate::datadogV2::model::AiGatewayNullableMaxReasoningLevel::UnparsedObject(_max_reasoning_level)) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "model_ids" => {
                            model_ids = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "models" => {
                            models = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "models_restricted" => {
                            if v.is_null() {
                                continue;
                            }
                            models_restricted =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provider_ids" => {
                            provider_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "providers" => {
                            providers = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "providers_restricted" => {
                            if v.is_null() {
                                continue;
                            }
                            providers_restricted =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "revision" => {
                            if v.is_null() {
                                continue;
                            }
                            revision = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "routing_rules" => {
                            routing_rules =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "routing_rules_restricted" => {
                            if v.is_null() {
                                continue;
                            }
                            routing_rules_restricted =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let allow_fast_mode =
                    allow_fast_mode.ok_or_else(|| M::Error::missing_field("allow_fast_mode"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let max_reasoning_level = max_reasoning_level
                    .ok_or_else(|| M::Error::missing_field("max_reasoning_level"))?;
                let model_ids = model_ids.ok_or_else(|| M::Error::missing_field("model_ids"))?;
                let models = models.ok_or_else(|| M::Error::missing_field("models"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let provider_ids =
                    provider_ids.ok_or_else(|| M::Error::missing_field("provider_ids"))?;
                let providers = providers.ok_or_else(|| M::Error::missing_field("providers"))?;
                let routing_rules =
                    routing_rules.ok_or_else(|| M::Error::missing_field("routing_rules"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;

                let content = AiGatewayModelGroupAttributes {
                    allow_fast_mode,
                    created_at,
                    expired,
                    expires_at,
                    max_reasoning_level,
                    model_ids,
                    models,
                    models_restricted,
                    name,
                    provider_ids,
                    providers,
                    providers_restricted,
                    revision,
                    routing_rules,
                    routing_rules_restricted,
                    updated_at,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayModelGroupAttributesVisitor)
    }
}
