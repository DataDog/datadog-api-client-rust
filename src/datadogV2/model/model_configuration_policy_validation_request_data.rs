// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data for validating a notification rule change.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConfigurationPolicyValidationRequestData {
    /// The notification rule change to validate. Set `notification_rule` to validate a create, `notification_rule_id` and `notification_rule` to validate an update, or only `notification_rule_id` to validate a delete. At least one of the two is required.
    #[serde(rename = "attributes")]
    pub attributes: crate::datadogV2::model::ConfigurationPolicyValidationRequestAttributes,
    /// Indicates that the resource is of type `configuration_policy_validations`.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::ConfigurationPolicyValidationType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ConfigurationPolicyValidationRequestData {
    pub fn new(
        attributes: crate::datadogV2::model::ConfigurationPolicyValidationRequestAttributes,
        type_: crate::datadogV2::model::ConfigurationPolicyValidationType,
    ) -> ConfigurationPolicyValidationRequestData {
        ConfigurationPolicyValidationRequestData {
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

impl<'de> Deserialize<'de> for ConfigurationPolicyValidationRequestData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ConfigurationPolicyValidationRequestDataVisitor;
        impl<'a> Visitor<'a> for ConfigurationPolicyValidationRequestDataVisitor {
            type Value = ConfigurationPolicyValidationRequestData;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attributes: Option<
                    crate::datadogV2::model::ConfigurationPolicyValidationRequestAttributes,
                > = None;
                let mut type_: Option<crate::datadogV2::model::ConfigurationPolicyValidationType> =
                    None;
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
                                    crate::datadogV2::model::ConfigurationPolicyValidationType::UnparsedObject(_type_) => {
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

                let content = ConfigurationPolicyValidationRequestData {
                    attributes,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ConfigurationPolicyValidationRequestDataVisitor)
    }
}
