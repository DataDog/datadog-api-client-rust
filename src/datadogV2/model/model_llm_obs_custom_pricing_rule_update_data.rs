// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data object of an update custom pricing rule request.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsCustomPricingRuleUpdateData {
    /// Fields to change on a custom pricing rule, applied as a JSON merge patch: a field left out
    /// keeps its value, and `null` clears it. `rule_type`, `provider_id`, `model_id`, and
    /// `service_tier` can't change; if sent, they must match the stored rule. A provider-wide rule
    /// has no `model_id`, so only an omitted `model_id` or `null` matches it.
    #[serde(rename = "attributes")]
    pub attributes: crate::datadogV2::model::LLMObsCustomPricingRuleUpdateAttributes,
    /// Resource type of a custom pricing rule.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::LLMObsCustomPricingRuleType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsCustomPricingRuleUpdateData {
    pub fn new(
        attributes: crate::datadogV2::model::LLMObsCustomPricingRuleUpdateAttributes,
        type_: crate::datadogV2::model::LLMObsCustomPricingRuleType,
    ) -> LLMObsCustomPricingRuleUpdateData {
        LLMObsCustomPricingRuleUpdateData {
            attributes,
            type_,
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

impl<'de> Deserialize<'de> for LLMObsCustomPricingRuleUpdateData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsCustomPricingRuleUpdateDataVisitor;
        impl<'a> Visitor<'a> for LLMObsCustomPricingRuleUpdateDataVisitor {
            type Value = LLMObsCustomPricingRuleUpdateData;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attributes: Option<
                    crate::datadogV2::model::LLMObsCustomPricingRuleUpdateAttributes,
                > = None;
                let mut type_: Option<crate::datadogV2::model::LLMObsCustomPricingRuleType> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "attributes" => {
                            attributes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::LLMObsCustomPricingRuleType::UnparsedObject(_type_) => {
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
                let attributes = attributes.ok_or_else(|| M::Error::missing_field("attributes"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = LLMObsCustomPricingRuleUpdateData {
                    attributes,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsCustomPricingRuleUpdateDataVisitor)
    }
}
