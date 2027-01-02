// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Fields to change on a custom pricing rule, applied as a JSON merge patch: a field left out
/// keeps its value, and `null` clears it. `rule_type`, `provider_id`, `model_id`, and
/// `service_tier` can't change; if sent, they must match the stored rule. A provider-wide rule
/// has no `model_id`, so only an omitted `model_id` or `null` matches it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsCustomPricingRuleUpdateAttributes {
    /// Whether the multiplier also applies to tool call rates. `null` sets it to `false`.
    #[serde(
        rename = "applies_to_tools",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub applies_to_tools: Option<Option<bool>>,
    /// Cached audio input rate, in USD per 1M tokens.
    #[serde(
        rename = "cache_audio_read_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub cache_audio_read_mtok: Option<Option<f64>>,
    /// Cached image input rate, in USD per 1M tokens.
    #[serde(
        rename = "cache_image_read_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub cache_image_read_mtok: Option<Option<f64>>,
    /// Cache-read input rate, in USD per 1M tokens.
    #[serde(
        rename = "cache_read_input_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub cache_read_input_mtok: Option<Option<f64>>,
    /// Cache-write input rate, in USD per 1M tokens.
    #[serde(
        rename = "cache_write_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub cache_write_mtok: Option<Option<f64>>,
    /// Long-context tiers, in strictly increasing `min_input_tokens` order. At most 10 tiers.
    /// Replaces the rule's tiers; `null` removes them.
    /// Only allowed on `custom_catalog_rates` and `custom_model` rules.
    #[serde(
        rename = "extra_tiers",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub extra_tiers: Option<Option<Vec<crate::datadogV2::model::LLMObsCustomPricingTier>>>,
    /// Audio input rate, in USD per 1M tokens.
    #[serde(
        rename = "input_audio_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub input_audio_mtok: Option<Option<f64>>,
    /// Image input rate, in USD per 1M tokens.
    #[serde(
        rename = "input_image_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub input_image_mtok: Option<Option<f64>>,
    /// The rule's model ID. Can't change.
    #[serde(
        rename = "model_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub model_id: Option<Option<String>>,
    /// Additional model names that a `custom_model` rule applies to. Set exactly one key:
    /// `equals`, `starts_with`, `ends_with`, or `contains` with a non-empty string, or `or`
    /// with a flat list of those conditions. Regular expressions, `and`, and nested `or`
    /// are not supported. The compact JSON must be at most 1 KiB.
    /// Only allowed on `custom_model` rules.
    #[serde(
        rename = "model_match",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub model_match: Option<Option<crate::datadogV2::model::LLMObsCustomPricingModelMatch>>,
    /// Factor applied to the public rates, greater than 0 and at most 50.
    #[serde(
        rename = "multiplier",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub multiplier: Option<Option<f64>>,
    /// Non-cached input rate, in USD per 1M tokens.
    #[serde(
        rename = "non_cached_input_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub non_cached_input_mtok: Option<Option<f64>>,
    /// Audio output rate, in USD per 1M tokens.
    #[serde(
        rename = "output_audio_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub output_audio_mtok: Option<Option<f64>>,
    /// Image output rate, in USD per 1M tokens.
    #[serde(
        rename = "output_image_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub output_image_mtok: Option<Option<f64>>,
    /// Output rate, in USD per 1M tokens.
    #[serde(
        rename = "output_mtok",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub output_mtok: Option<Option<f64>>,
    /// The rule's provider ID. Can't change.
    #[serde(
        rename = "provider_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub provider_id: Option<Option<String>>,
    /// How the rule prices spans.
    /// `multiplier_for_model` scales the public rates of one catalog model.
    /// `multiplier_for_provider` scales the public rates of every catalog model from a provider.
    /// `custom_catalog_rates` overrides some or all public rates of a catalog model.
    /// `custom_model` prices a model that is not in the public catalog.
    #[serde(rename = "rule_type")]
    pub rule_type: Option<crate::datadogV2::model::LLMObsCustomPricingRuleKind>,
    /// The provider service tier the rule applies to. Only `standard` is supported.
    #[serde(rename = "service_tier")]
    pub service_tier: Option<crate::datadogV2::model::LLMObsCustomPricingServiceTier>,
    /// Storage search rate, in USD per 1,000 calls.
    #[serde(
        rename = "storage_search_kcall",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub storage_search_kcall: Option<Option<f64>>,
    /// Web search rate, in USD per 1,000 calls.
    #[serde(
        rename = "web_search_kcall",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub web_search_kcall: Option<Option<f64>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsCustomPricingRuleUpdateAttributes {
    pub fn new() -> LLMObsCustomPricingRuleUpdateAttributes {
        LLMObsCustomPricingRuleUpdateAttributes {
            applies_to_tools: None,
            cache_audio_read_mtok: None,
            cache_image_read_mtok: None,
            cache_read_input_mtok: None,
            cache_write_mtok: None,
            extra_tiers: None,
            input_audio_mtok: None,
            input_image_mtok: None,
            model_id: None,
            model_match: None,
            multiplier: None,
            non_cached_input_mtok: None,
            output_audio_mtok: None,
            output_image_mtok: None,
            output_mtok: None,
            provider_id: None,
            rule_type: None,
            service_tier: None,
            storage_search_kcall: None,
            web_search_kcall: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn applies_to_tools(mut self, value: Option<bool>) -> Self {
        self.applies_to_tools = Some(value);
        self
    }

    pub fn cache_audio_read_mtok(mut self, value: Option<f64>) -> Self {
        self.cache_audio_read_mtok = Some(value);
        self
    }

    pub fn cache_image_read_mtok(mut self, value: Option<f64>) -> Self {
        self.cache_image_read_mtok = Some(value);
        self
    }

    pub fn cache_read_input_mtok(mut self, value: Option<f64>) -> Self {
        self.cache_read_input_mtok = Some(value);
        self
    }

    pub fn cache_write_mtok(mut self, value: Option<f64>) -> Self {
        self.cache_write_mtok = Some(value);
        self
    }

    pub fn extra_tiers(
        mut self,
        value: Option<Vec<crate::datadogV2::model::LLMObsCustomPricingTier>>,
    ) -> Self {
        self.extra_tiers = Some(value);
        self
    }

    pub fn input_audio_mtok(mut self, value: Option<f64>) -> Self {
        self.input_audio_mtok = Some(value);
        self
    }

    pub fn input_image_mtok(mut self, value: Option<f64>) -> Self {
        self.input_image_mtok = Some(value);
        self
    }

    pub fn model_id(mut self, value: Option<String>) -> Self {
        self.model_id = Some(value);
        self
    }

    pub fn model_match(
        mut self,
        value: Option<crate::datadogV2::model::LLMObsCustomPricingModelMatch>,
    ) -> Self {
        self.model_match = Some(value);
        self
    }

    pub fn multiplier(mut self, value: Option<f64>) -> Self {
        self.multiplier = Some(value);
        self
    }

    pub fn non_cached_input_mtok(mut self, value: Option<f64>) -> Self {
        self.non_cached_input_mtok = Some(value);
        self
    }

    pub fn output_audio_mtok(mut self, value: Option<f64>) -> Self {
        self.output_audio_mtok = Some(value);
        self
    }

    pub fn output_image_mtok(mut self, value: Option<f64>) -> Self {
        self.output_image_mtok = Some(value);
        self
    }

    pub fn output_mtok(mut self, value: Option<f64>) -> Self {
        self.output_mtok = Some(value);
        self
    }

    pub fn provider_id(mut self, value: Option<String>) -> Self {
        self.provider_id = Some(value);
        self
    }

    pub fn rule_type(
        mut self,
        value: crate::datadogV2::model::LLMObsCustomPricingRuleKind,
    ) -> Self {
        self.rule_type = Some(value);
        self
    }

    pub fn service_tier(
        mut self,
        value: crate::datadogV2::model::LLMObsCustomPricingServiceTier,
    ) -> Self {
        self.service_tier = Some(value);
        self
    }

    pub fn storage_search_kcall(mut self, value: Option<f64>) -> Self {
        self.storage_search_kcall = Some(value);
        self
    }

    pub fn web_search_kcall(mut self, value: Option<f64>) -> Self {
        self.web_search_kcall = Some(value);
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

impl Default for LLMObsCustomPricingRuleUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for LLMObsCustomPricingRuleUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsCustomPricingRuleUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for LLMObsCustomPricingRuleUpdateAttributesVisitor {
            type Value = LLMObsCustomPricingRuleUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applies_to_tools: Option<Option<bool>> = None;
                let mut cache_audio_read_mtok: Option<Option<f64>> = None;
                let mut cache_image_read_mtok: Option<Option<f64>> = None;
                let mut cache_read_input_mtok: Option<Option<f64>> = None;
                let mut cache_write_mtok: Option<Option<f64>> = None;
                let mut extra_tiers: Option<
                    Option<Vec<crate::datadogV2::model::LLMObsCustomPricingTier>>,
                > = None;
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
                let mut provider_id: Option<Option<String>> = None;
                let mut rule_type: Option<crate::datadogV2::model::LLMObsCustomPricingRuleKind> =
                    None;
                let mut service_tier: Option<
                    crate::datadogV2::model::LLMObsCustomPricingServiceTier,
                > = None;
                let mut storage_search_kcall: Option<Option<f64>> = None;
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
                            if v.is_null() {
                                continue;
                            }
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
                            if v.is_null() {
                                continue;
                            }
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
                        "storage_search_kcall" => {
                            if v.as_str() == Some("") {
                                continue;
                            }
                            storage_search_kcall =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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

                let content = LLMObsCustomPricingRuleUpdateAttributes {
                    applies_to_tools,
                    cache_audio_read_mtok,
                    cache_image_read_mtok,
                    cache_read_input_mtok,
                    cache_write_mtok,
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
                    storage_search_kcall,
                    web_search_kcall,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsCustomPricingRuleUpdateAttributesVisitor)
    }
}
