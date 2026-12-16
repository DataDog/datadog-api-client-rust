// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Converts a Page title or description to lowercase.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RoutingRuleLowercaseTransformation {
    /// The Page text field to transform.
    #[serde(rename = "field")]
    pub field: crate::datadogV2::model::RoutingRuleTransformationField,
    /// Indicates that the transformation lowercases a Page text field.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::RoutingRuleLowercaseTransformationType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RoutingRuleLowercaseTransformation {
    pub fn new(
        field: crate::datadogV2::model::RoutingRuleTransformationField,
        type_: crate::datadogV2::model::RoutingRuleLowercaseTransformationType,
    ) -> RoutingRuleLowercaseTransformation {
        RoutingRuleLowercaseTransformation {
            field,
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

impl<'de> Deserialize<'de> for RoutingRuleLowercaseTransformation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RoutingRuleLowercaseTransformationVisitor;
        impl<'a> Visitor<'a> for RoutingRuleLowercaseTransformationVisitor {
            type Value = RoutingRuleLowercaseTransformation;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut field: Option<crate::datadogV2::model::RoutingRuleTransformationField> =
                    None;
                let mut type_: Option<
                    crate::datadogV2::model::RoutingRuleLowercaseTransformationType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "field" => {
                            field = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _field) = field {
                                match _field {
                                    crate::datadogV2::model::RoutingRuleTransformationField::UnparsedObject(_field) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::RoutingRuleLowercaseTransformationType::UnparsedObject(_type_) => {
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
                let field = field.ok_or_else(|| M::Error::missing_field("field"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = RoutingRuleLowercaseTransformation {
                    field,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RoutingRuleLowercaseTransformationVisitor)
    }
}
