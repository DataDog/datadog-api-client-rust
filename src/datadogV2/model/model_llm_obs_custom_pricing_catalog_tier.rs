// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Public rates of a catalog model for an input token range. A rate that is `null` isn't
/// defined in the catalog.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsCustomPricingCatalogTier {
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
    /// Audio input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "input_audio_mtok")]
    pub input_audio_mtok: Option<f64>,
    /// Image input rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "input_image_mtok")]
    pub input_image_mtok: Option<f64>,
    /// The input token count up to which the tier applies. `null` for the last tier.
    #[serialize_always]
    #[serde(rename = "max_input_tokens")]
    pub max_input_tokens: Option<i64>,
    /// The input token count from which the tier applies.
    #[serde(rename = "min_input_tokens")]
    pub min_input_tokens: i64,
    /// Non-cached input rate, in USD per 1M tokens.
    #[serde(rename = "non_cached_input_mtok")]
    pub non_cached_input_mtok: f64,
    /// Audio output rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "output_audio_mtok")]
    pub output_audio_mtok: Option<f64>,
    /// Image output rate, in USD per 1M tokens.
    #[serialize_always]
    #[serde(rename = "output_image_mtok")]
    pub output_image_mtok: Option<f64>,
    /// Output rate, in USD per 1M tokens.
    #[serde(rename = "output_mtok")]
    pub output_mtok: f64,
    /// Storage search rate, in USD per 1,000 calls.
    #[serialize_always]
    #[serde(rename = "storage_search_kcall")]
    pub storage_search_kcall: Option<f64>,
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

impl LLMObsCustomPricingCatalogTier {
    pub fn new(
        cache_audio_read_mtok: Option<f64>,
        cache_image_read_mtok: Option<f64>,
        cache_read_input_mtok: Option<f64>,
        cache_write_mtok: Option<f64>,
        input_audio_mtok: Option<f64>,
        input_image_mtok: Option<f64>,
        max_input_tokens: Option<i64>,
        min_input_tokens: i64,
        non_cached_input_mtok: f64,
        output_audio_mtok: Option<f64>,
        output_image_mtok: Option<f64>,
        output_mtok: f64,
        storage_search_kcall: Option<f64>,
        web_search_kcall: Option<f64>,
    ) -> LLMObsCustomPricingCatalogTier {
        LLMObsCustomPricingCatalogTier {
            cache_audio_read_mtok,
            cache_image_read_mtok,
            cache_read_input_mtok,
            cache_write_mtok,
            input_audio_mtok,
            input_image_mtok,
            max_input_tokens,
            min_input_tokens,
            non_cached_input_mtok,
            output_audio_mtok,
            output_image_mtok,
            output_mtok,
            storage_search_kcall,
            web_search_kcall,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn additional_properties(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.additional_properties = value;
        self
    }
}

impl<'de> Deserialize<'de> for LLMObsCustomPricingCatalogTier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsCustomPricingCatalogTierVisitor;
        impl<'a> Visitor<'a> for LLMObsCustomPricingCatalogTierVisitor {
            type Value = LLMObsCustomPricingCatalogTier;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cache_audio_read_mtok: Option<Option<f64>> = None;
                let mut cache_image_read_mtok: Option<Option<f64>> = None;
                let mut cache_read_input_mtok: Option<Option<f64>> = None;
                let mut cache_write_mtok: Option<Option<f64>> = None;
                let mut input_audio_mtok: Option<Option<f64>> = None;
                let mut input_image_mtok: Option<Option<f64>> = None;
                let mut max_input_tokens: Option<Option<i64>> = None;
                let mut min_input_tokens: Option<i64> = None;
                let mut non_cached_input_mtok: Option<f64> = None;
                let mut output_audio_mtok: Option<Option<f64>> = None;
                let mut output_image_mtok: Option<Option<f64>> = None;
                let mut output_mtok: Option<f64> = None;
                let mut storage_search_kcall: Option<Option<f64>> = None;
                let mut web_search_kcall: Option<Option<f64>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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
                        "max_input_tokens" => {
                            max_input_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "min_input_tokens" => {
                            min_input_tokens =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "non_cached_input_mtok" => {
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
                            output_mtok =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let cache_audio_read_mtok = cache_audio_read_mtok
                    .ok_or_else(|| M::Error::missing_field("cache_audio_read_mtok"))?;
                let cache_image_read_mtok = cache_image_read_mtok
                    .ok_or_else(|| M::Error::missing_field("cache_image_read_mtok"))?;
                let cache_read_input_mtok = cache_read_input_mtok
                    .ok_or_else(|| M::Error::missing_field("cache_read_input_mtok"))?;
                let cache_write_mtok =
                    cache_write_mtok.ok_or_else(|| M::Error::missing_field("cache_write_mtok"))?;
                let input_audio_mtok =
                    input_audio_mtok.ok_or_else(|| M::Error::missing_field("input_audio_mtok"))?;
                let input_image_mtok =
                    input_image_mtok.ok_or_else(|| M::Error::missing_field("input_image_mtok"))?;
                let max_input_tokens =
                    max_input_tokens.ok_or_else(|| M::Error::missing_field("max_input_tokens"))?;
                let min_input_tokens =
                    min_input_tokens.ok_or_else(|| M::Error::missing_field("min_input_tokens"))?;
                let non_cached_input_mtok = non_cached_input_mtok
                    .ok_or_else(|| M::Error::missing_field("non_cached_input_mtok"))?;
                let output_audio_mtok = output_audio_mtok
                    .ok_or_else(|| M::Error::missing_field("output_audio_mtok"))?;
                let output_image_mtok = output_image_mtok
                    .ok_or_else(|| M::Error::missing_field("output_image_mtok"))?;
                let output_mtok =
                    output_mtok.ok_or_else(|| M::Error::missing_field("output_mtok"))?;
                let storage_search_kcall = storage_search_kcall
                    .ok_or_else(|| M::Error::missing_field("storage_search_kcall"))?;
                let web_search_kcall =
                    web_search_kcall.ok_or_else(|| M::Error::missing_field("web_search_kcall"))?;

                let content = LLMObsCustomPricingCatalogTier {
                    cache_audio_read_mtok,
                    cache_image_read_mtok,
                    cache_read_input_mtok,
                    cache_write_mtok,
                    input_audio_mtok,
                    input_image_mtok,
                    max_input_tokens,
                    min_input_tokens,
                    non_cached_input_mtok,
                    output_audio_mtok,
                    output_image_mtok,
                    output_mtok,
                    storage_search_kcall,
                    web_search_kcall,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsCustomPricingCatalogTierVisitor)
    }
}
