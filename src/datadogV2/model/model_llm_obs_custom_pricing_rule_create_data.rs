// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data object of a create custom pricing rule request.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LLMObsCustomPricingRuleCreateData {
    /// Attributes of a new custom pricing rule. Rate fields are in USD per 1M tokens (`*_mtok`)
    /// or USD per 1,000 calls (`*_kcall`), between 0 and 5000. A rate left out isn't set by the rule,
    /// so spans fall back to the next matching rule or the public rate.
    #[serde(rename = "attributes")]
    pub attributes: crate::datadogV2::model::LLMObsCustomPricingRuleCreateAttributes,
    /// Resource type of a custom pricing rule.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::LLMObsCustomPricingRuleType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl LLMObsCustomPricingRuleCreateData {
    pub fn new(
        attributes: crate::datadogV2::model::LLMObsCustomPricingRuleCreateAttributes,
        type_: crate::datadogV2::model::LLMObsCustomPricingRuleType,
    ) -> LLMObsCustomPricingRuleCreateData {
        LLMObsCustomPricingRuleCreateData {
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

impl<'de> Deserialize<'de> for LLMObsCustomPricingRuleCreateData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LLMObsCustomPricingRuleCreateDataVisitor;
        impl<'a> Visitor<'a> for LLMObsCustomPricingRuleCreateDataVisitor {
            type Value = LLMObsCustomPricingRuleCreateData;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attributes: Option<
                    crate::datadogV2::model::LLMObsCustomPricingRuleCreateAttributes,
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

                let content = LLMObsCustomPricingRuleCreateData {
                    attributes,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(LLMObsCustomPricingRuleCreateDataVisitor)
    }
}
