// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a stored custom pricing rule. A rate that is `null` isn't set by the rule,
/// so spans fall back to the next matching rule or the public rate.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsCustomPricingRuleAttributes {
    /// Whether the multiplier also applies to tool call rates.
    #[serde(rename = "applies_to_tools")]
    pub applies_to_tools: bool,
    /// Cached audio input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "cache_audio_read_mtok")]
    pub cache_audio_read_mtok: Option<f64>,
    /// Cached image input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "cache_image_read_mtok")]
    pub cache_image_read_mtok: Option<f64>,
    /// Cache-read input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "cache_read_input_mtok")]
    pub cache_read_input_mtok: Option<f64>,
    /// Cache-write input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "cache_write_mtok")]
    pub cache_write_mtok: Option<f64>,
    /// When the rule was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the user who created the rule.
    #[serde(rename = "created_by")]
    pub created_by: uuid::Uuid,
    /// Long-context tiers, in strictly increasing `min_input_tokens` order. At most 10 tiers.
    /// Only allowed on `custom_catalog_rates` and `custom_model` rules.
    #[serde(rename = "extra_tiers")]
    pub extra_tiers: Vec<crate::datadogV2::model::LLMObsCustomPricingTier>,
    /// Audio input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "input_audio_mtok")]
    pub input_audio_mtok: Option<f64>,
    /// Image input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "input_image_mtok")]
    pub input_image_mtok: Option<f64>,
    /// The lowercase model ID. `null` on `multiplier_for_provider` rules.
    #[serialize_always]
    #[serde(rename = "model_id")]
    pub model_id: Option<String>,
    /// Additional model names that a `custom_model` rule applies to. Set exactly one key:
    /// `equals`, `starts_with`, `ends_with`, or `contains` with a non-empty string, or `or`
    /// with a flat list of those conditions. Regular expressions, `and`, and nested `or`
    /// are not supported. The compact JSON must be at most 1 KiB.
    /// Only allowed on `custom_model` rules.
    #[serialize_always]
    #[serde(rename = "model_match")]
    pub model_match: Option<crate::datadogV2::model::LLMObsCustomPricingModelMatch>,
    /// Factor applied to the public rates. Set on multiplier rules only.
    #[serialize_always]
    #[serde(rename = "multiplier")]
    pub multiplier: Option<f64>,
    /// Non-cached input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "non_cached_input_mtok")]
    pub non_cached_input_mtok: Option<f64>,
    /// Audio output rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "output_audio_mtok")]
    pub output_audio_mtok: Option<f64>,
    /// Image output rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "output_image_mtok")]
    pub output_image_mtok: Option<f64>,
    /// Output rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "output_mtok")]
    pub output_mtok: Option<f64>,
    /// The lowercase provider ID.
    #[serde(rename = "provider_id")]
    pub provider_id: String,
    /// How the rule prices spans.
    /// `multiplier_for_model` scales the public rates of one catalog model.
    /// `multiplier_for_provider` scales the public rates of every catalog model from a provider.
    /// `custom_catalog_rates` overrides some or all public rates of a catalog model.
    /// `custom_model` prices a model that is not in the public catalog.
    #[serde(rename = "rule_type")]
    pub rule_type: crate::datadogV2::model::LLMObsCustomPricingRuleKind,
    /// The provider service tier the rule applies to. Only `standard` is supported.
    #[serde(rename = "service_tier")]
    pub service_tier: crate::datadogV2::model::LLMObsCustomPricingServiceTier,
    /// Whether the rule still lines up with the public pricing catalog.
    /// `active` rules price matching spans. `unmatched` rules name a provider or model that is no
    /// longer in the catalog. The rule is kept, but no span resolves to it.
    /// `custom_model` rules don't depend on the catalog, so they are always `active`.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::LLMObsCustomPricingRuleStatus,
    /// Storage search rate, in USD per 1,000 calls.
    #[serialize_always]
    #[serde(rename = "storage_search_kcall")]
    pub storage_search_kcall: Option<f64>,
    /// When the rule was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the user who last updated the rule.
    #[serde(rename = "updated_by")]
    pub updated_by: uuid::Uuid,
    /// Warnings about the rule, returned on create and update only. For example, the API returns a warning
    /// for a `custom_model` rule whose ID the catalog prices as another model, or for a `custom_catalog_rates`
    /// rule that sets base rates without `extra_tiers` on a model with public long-context tiers.
    #[serde(rename = "warnings")]
    pub warnings: Option<Vec<String>>,
    /// Web search rate, in USD per 1,000 calls.
    #[serialize_always]
    #[serde(rename = "web_search_kcall")]
    pub web_search_kcall: Option<f64>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsCustomPricingRuleAttributes {
    pub fn new(
        applies_to_tools: bool,
        cache_audio_read_mtok: Option<f64>,
        cache_image_read_mtok: Option<f64>,
        cache_read_input_mtok: Option<f64>,
        cache_write_mtok: Option<f64>,
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: uuid::Uuid,
        extra_tiers: Vec<crate::datadogV2::model::LLMObsCustomPricingTier>,
        input_audio_mtok: Option<f64>,
        input_image_mtok: Option<f64>,
        model_id: Option<String>,
        model_match: Option<crate::datadogV2::model::LLMObsCustomPricingModelMatch>,
        multiplier: Option<f64>,
        non_cached_input_mtok: Option<f64>,
        output_audio_mtok: Option<f64>,
        output_image_mtok: Option<f64>,
        output_mtok: Option<f64>,
        provider_id: String,
        rule_type: crate::datadogV2::model::LLMObsCustomPricingRuleKind,
        service_tier: crate::datadogV2::model::LLMObsCustomPricingServiceTier,
        status: crate::datadogV2::model::LLMObsCustomPricingRuleStatus,
        storage_search_kcall: Option<f64>,
        updated_at: chrono::DateTime<chrono::Utc>,
        updated_by: uuid::Uuid,
        web_search_kcall: Option<f64>,
    ) -> LLMObsCustomPricingRuleAttributes {
        LLMObsCustomPricingRuleAttributes {
            applies_to_tools,
            cache_audio_read_mtok,
            cache_image_read_mtok,
            cache_read_input_mtok,
            cache_write_mtok,
            created_at,
            created_by,
            extra_tiers,
            input_audio_mtok,
            input_image_mtok,
            model_id,
            model_match,
            multiplier,
            non_cached_input_mtok,
            output_audio_mtok,
            output_image_mtok,
            output_mtok,
            provider_id,
            rule_type,
            service_tier,
            status,
            storage_search_kcall,
            updated_at,
            updated_by,
            warnings: None,
            web_search_kcall,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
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

impl<'de> Deserialize<'de> for LLMObsCustomPricingRuleAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsCustomPricingRuleAttributesVisitor;
        impl<'a> Visitor<'a> for LLMObsCustomPricingRuleAttributesVisitor {
            type Value = LLMObsCustomPricingRuleAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applies_to_tools: Option<bool> = None;
                let mut cache_audio_read_mtok: Option<Option<f64>> = None;
                let mut cache_image_read_mtok: Option<Option<f64>> = None;
                let mut cache_read_input_mtok: Option<Option<f64>> = None;
                let mut cache_write_mtok: Option<Option<f64>> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by: Option<uuid::Uuid> = None;
                let mut extra_tiers: Option<Vec<crate::datadogV2::model::LLMObsCustomPricingTier>> =
                    None;
                let mut input_audio_mtok: Option<Option<f64>> = None;
                let mut input_image_mtok: Option<Option<f64>> = None;
                let mut model_id: Option<Option<String>> = None;
                let mut model_match: Option<
                    Option<crate::datadogV2::model::LLMObsCustomPricingModelMatch>,
                > = None;
                let mut multiplier: Option<Option<f64>> = None;
                let mut non_cached_input_mtok: Option<Option<f64>> = None;
                let mut output_audio_mtok: Option<Option<f64>> = None;
                let mut output_image_mtok: Option<Option<f64>> = None;
                let mut output_mtok: Option<Option<f64>> = None;
                let mut provider_id: Option<String> = None;
                let mut rule_type: Option<crate::datadogV2::model::LLMObsCustomPricingRuleKind> =
                    None;
                let mut service_tier: Option<
                    crate::datadogV2::model::LLMObsCustomPricingServiceTier,
                > = None;
                let mut status: Option<crate::datadogV2::model::LLMObsCustomPricingRuleStatus> =
                    None;
                let mut storage_search_kcall: Option<Option<f64>> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut updated_by: Option<uuid::Uuid> = None;
                let mut warnings: Option<Vec<String>> = None;
                let mut web_search_kcall: Option<Option<f64>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "applies_to_tools" => {
                            applies_to_tools =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cache_audio_read_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            cache_audio_read_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cache_image_read_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            cache_image_read_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cache_read_input_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            cache_read_input_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cache_write_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            cache_write_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by" => {
                            created_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "extra_tiers" => {
                            extra_tiers =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "input_audio_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            input_audio_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "input_image_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            input_image_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model_id" => {
                            model_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model_match" => {
                            model_match =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "multiplier" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            multiplier = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "non_cached_input_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            non_cached_input_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "output_audio_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            output_audio_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "output_image_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            output_image_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "output_mtok" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            output_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provider_id" => {
                            provider_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "rule_type" => {
                            rule_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _rule_type) = rule_type {
                                match _rule_type {
                                    crate::datadogV2::model::LLMObsCustomPricingRuleKind::UnparsedObject(_rule_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "service_tier" => {
                            service_tier =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _service_tier) = service_tier {
                                match _service_tier {
                                    crate::datadogV2::model::LLMObsCustomPricingServiceTier::UnparsedObject(_service_tier) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::LLMObsCustomPricingRuleStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "storage_search_kcall" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            storage_search_kcall =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "warnings" => {
                            if v.is_null() {
                                continue;
                            }
                            warnings = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "web_search_kcall" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            web_search_kcall =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let applies_to_tools =
                    applies_to_tools.ok_or_else(|| M::Error::missing_field("applies_to_tools"))?;
                let cache_audio_read_mtok = cache_audio_read_mtok
                    .ok_or_else(|| M::Error::missing_field("cache_audio_read_mtok"))?;
                let cache_image_read_mtok = cache_image_read_mtok
                    .ok_or_else(|| M::Error::missing_field("cache_image_read_mtok"))?;
                let cache_read_input_mtok = cache_read_input_mtok
                    .ok_or_else(|| M::Error::missing_field("cache_read_input_mtok"))?;
                let cache_write_mtok =
                    cache_write_mtok.ok_or_else(|| M::Error::missing_field("cache_write_mtok"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_by = created_by.ok_or_else(|| M::Error::missing_field("created_by"))?;
                let extra_tiers =
                    extra_tiers.ok_or_else(|| M::Error::missing_field("extra_tiers"))?;
                let input_audio_mtok =
                    input_audio_mtok.ok_or_else(|| M::Error::missing_field("input_audio_mtok"))?;
                let input_image_mtok =
                    input_image_mtok.ok_or_else(|| M::Error::missing_field("input_image_mtok"))?;
                let model_id = model_id.ok_or_else(|| M::Error::missing_field("model_id"))?;
                let model_match =
                    model_match.ok_or_else(|| M::Error::missing_field("model_match"))?;
                let multiplier = multiplier.ok_or_else(|| M::Error::missing_field("multiplier"))?;
                let non_cached_input_mtok = non_cached_input_mtok
                    .ok_or_else(|| M::Error::missing_field("non_cached_input_mtok"))?;
                let output_audio_mtok = output_audio_mtok
                    .ok_or_else(|| M::Error::missing_field("output_audio_mtok"))?;
                let output_image_mtok = output_image_mtok
                    .ok_or_else(|| M::Error::missing_field("output_image_mtok"))?;
                let output_mtok =
                    output_mtok.ok_or_else(|| M::Error::missing_field("output_mtok"))?;
                let provider_id =
                    provider_id.ok_or_else(|| M::Error::missing_field("provider_id"))?;
                let rule_type = rule_type.ok_or_else(|| M::Error::missing_field("rule_type"))?;
                let service_tier =
                    service_tier.ok_or_else(|| M::Error::missing_field("service_tier"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let storage_search_kcall = storage_search_kcall
                    .ok_or_else(|| M::Error::missing_field("storage_search_kcall"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;
                let updated_by = updated_by.ok_or_else(|| M::Error::missing_field("updated_by"))?;
                let web_search_kcall =
                    web_search_kcall.ok_or_else(|| M::Error::missing_field("web_search_kcall"))?;

                let content = LLMObsCustomPricingRuleAttributes {
                    applies_to_tools,
                    cache_audio_read_mtok,
                    cache_image_read_mtok,
                    cache_read_input_mtok,
                    cache_write_mtok,
                    created_at,
                    created_by,
                    extra_tiers,
                    input_audio_mtok,
                    input_image_mtok,
                    model_id,
                    model_match,
                    multiplier,
                    non_cached_input_mtok,
                    output_audio_mtok,
                    output_image_mtok,
                    output_mtok,
                    provider_id,
                    rule_type,
                    service_tier,
                    status,
                    storage_search_kcall,
                    updated_at,
                    updated_by,
                    warnings,
                    web_search_kcall,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsCustomPricingRuleAttributesVisitor)
    }
}
