// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// An attribute added to the trace, set either to a literal `value` or to the request data at `address`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ApplicationSecurityWafCustomRuleOutputAttribute {
    /// Input from the request on which the condition should apply.
    #[serde(rename = "address")]
    pub address:
        Option<crate::datadogV2::model::ApplicationSecurityWafCustomRuleConditionInputAddress>,
    /// The path to a specific value inside the request data.
    #[serde(rename = "key_path")]
    pub key_path: Option<Vec<String>>,
    /// The attribute path in the trace, in dot notation.
    #[serde(rename = "path")]
    pub path: String,
    /// The transformers applied to the request data. At most 10.
    #[serde(rename = "transformers")]
    pub transformers:
        Option<Vec<crate::datadogV2::model::ApplicationSecurityWafCustomRuleTransformer>>,
    /// A literal value, string or number.
    #[serde(rename = "value")]
    pub value:
        Option<crate::datadogV2::model::ApplicationSecurityWafCustomRuleOutputAttributeValue>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ApplicationSecurityWafCustomRuleOutputAttribute {
    pub fn new(path: String) -> ApplicationSecurityWafCustomRuleOutputAttribute {
        ApplicationSecurityWafCustomRuleOutputAttribute {
            address: None,
            key_path: None,
            path,
            transformers: None,
            value: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn address(
        mut self,
        value: crate::datadogV2::model::ApplicationSecurityWafCustomRuleConditionInputAddress,
    ) -> Self {
        self.address = Some(value);
        self
    }

    pub fn key_path(mut self, value: Vec<String>) -> Self {
        self.key_path = Some(value);
        self
    }

    pub fn transformers(
        mut self,
        value: Vec<crate::datadogV2::model::ApplicationSecurityWafCustomRuleTransformer>,
    ) -> Self {
        self.transformers = Some(value);
        self
    }

    pub fn value(
        mut self,
        value: crate::datadogV2::model::ApplicationSecurityWafCustomRuleOutputAttributeValue,
    ) -> Self {
        self.value = Some(value);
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

impl<'de> Deserialize<'de> for ApplicationSecurityWafCustomRuleOutputAttribute {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ApplicationSecurityWafCustomRuleOutputAttributeVisitor;
        impl<'a> Visitor<'a> for ApplicationSecurityWafCustomRuleOutputAttributeVisitor {
            type Value = ApplicationSecurityWafCustomRuleOutputAttribute;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut address: Option<
                    crate::datadogV2::model::ApplicationSecurityWafCustomRuleConditionInputAddress,
                > = None;
                let mut key_path: Option<Vec<String>> = None;
                let mut path: Option<String> = None;
                let mut transformers: Option<
                    Vec<crate::datadogV2::model::ApplicationSecurityWafCustomRuleTransformer>,
                > = None;
                let mut value: Option<
                    crate::datadogV2::model::ApplicationSecurityWafCustomRuleOutputAttributeValue,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "address" => {
                            if v.is_null() {
                                continue;
                            }
                            address = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _address) = address {
                                match _address {
                                    crate::datadogV2::model::ApplicationSecurityWafCustomRuleConditionInputAddress::UnparsedObject(_address) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "key_path" => {
                            if v.is_null() {
                                continue;
                            }
                            key_path = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "path" => {
                            path = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "transformers" => {
                            if v.is_null() {
                                continue;
                            }
                            transformers =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            if v.is_null() {
                                continue;
                            }
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _value) = value {
                                match _value {
                                    crate::datadogV2::model::ApplicationSecurityWafCustomRuleOutputAttributeValue::UnparsedObject(_value) => {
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
                let path = path.ok_or_else(|| M::Error::missing_field("path"))?;

                let content = ApplicationSecurityWafCustomRuleOutputAttribute {
                    address,
                    key_path,
                    path,
                    transformers,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ApplicationSecurityWafCustomRuleOutputAttributeVisitor)
    }
}
