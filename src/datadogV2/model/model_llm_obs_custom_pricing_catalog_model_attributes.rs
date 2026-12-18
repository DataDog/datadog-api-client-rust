// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A public catalog model's rates, with the organization's rules that apply to it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsCustomPricingCatalogModelAttributes {
    /// The catalog model ID, in the catalog's casing.
    #[serde(rename = "model_id")]
    pub model_id: String,
    /// An organization rule that applies to a catalog model, or `null` if there is none.
    #[serialize_always]
    #[serde(rename = "model_rule")]
    pub model_rule: Option<crate::datadogV2::model::LLMObsCustomPricingCatalogRule>,
    /// The catalog provider ID.
    #[serde(rename = "provider_id")]
    pub provider_id: String,
    /// The provider's display name.
    #[serde(rename = "provider_name")]
    pub provider_name: String,
    /// An organization rule that applies to a catalog model, or `null` if there is none.
    #[serialize_always]
    #[serde(rename = "provider_rule")]
    pub provider_rule: Option<crate::datadogV2::model::LLMObsCustomPricingCatalogRule>,
    /// The model's public pricing tiers, in increasing `min_input_tokens` order.
    #[serde(rename = "tiers")]
    pub tiers: Vec<crate::datadogV2::model::LLMObsCustomPricingCatalogTier>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsCustomPricingCatalogModelAttributes {
    pub fn new(
        model_id: String,
        model_rule: Option<crate::datadogV2::model::LLMObsCustomPricingCatalogRule>,
        provider_id: String,
        provider_name: String,
        provider_rule: Option<crate::datadogV2::model::LLMObsCustomPricingCatalogRule>,
        tiers: Vec<crate::datadogV2::model::LLMObsCustomPricingCatalogTier>,
    ) -> LLMObsCustomPricingCatalogModelAttributes {
        LLMObsCustomPricingCatalogModelAttributes {
            model_id,
            model_rule,
            provider_id,
            provider_name,
            provider_rule,
            tiers,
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

impl<'de> Deserialize<'de> for LLMObsCustomPricingCatalogModelAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsCustomPricingCatalogModelAttributesVisitor;
        impl<'a> Visitor<'a> for LLMObsCustomPricingCatalogModelAttributesVisitor {
            type Value = LLMObsCustomPricingCatalogModelAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut model_id: Option<String> = None;
                let mut model_rule: Option<
                    Option<crate::datadogV2::model::LLMObsCustomPricingCatalogRule>,
                > = None;
                let mut provider_id: Option<String> = None;
                let mut provider_name: Option<String> = None;
                let mut provider_rule: Option<
                    Option<crate::datadogV2::model::LLMObsCustomPricingCatalogRule>,
                > = None;
                let mut tiers: Option<
                    Vec<crate::datadogV2::model::LLMObsCustomPricingCatalogTier>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "model_id" => {
                            model_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "model_rule" => {
                            model_rule = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provider_id" => {
                            provider_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provider_name" => {
                            provider_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provider_rule" => {
                            provider_rule =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tiers" => {
                            tiers = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let model_id = model_id.ok_or_else(|| M::Error::missing_field("model_id"))?;
                let model_rule = model_rule.ok_or_else(|| M::Error::missing_field("model_rule"))?;
                let provider_id =
                    provider_id.ok_or_else(|| M::Error::missing_field("provider_id"))?;
                let provider_name =
                    provider_name.ok_or_else(|| M::Error::missing_field("provider_name"))?;
                let provider_rule =
                    provider_rule.ok_or_else(|| M::Error::missing_field("provider_rule"))?;
                let tiers = tiers.ok_or_else(|| M::Error::missing_field("tiers"))?;

                let content = LLMObsCustomPricingCatalogModelAttributes {
                    model_id,
                    model_rule,
                    provider_id,
                    provider_name,
                    provider_rule,
                    tiers,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsCustomPricingCatalogModelAttributesVisitor)
    }
}
