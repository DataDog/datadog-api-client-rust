// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// An inline condition to write in a saved filter. Nested saved-filter references are not supported.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SavedFilterConditionRequest {
    /// The attribute evaluated by the condition.
    #[serde(rename = "attribute")]
    pub attribute: String,
    /// The comparison operator used by a saved filter condition.
    #[serde(rename = "operator")]
    pub operator: crate::datadogV2::model::SavedFilterConditionOperator,
    /// Nested saved-filter references are not supported. Omit this field or send null. All non-null values are rejected.
    #[serde(
        rename = "saved_filter_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub saved_filter_id: Option<Option<String>>,
    /// Values used by the condition operator. Values must satisfy the selected operator and the organization targeting limits.
    #[serde(rename = "value")]
    pub value: Vec<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SavedFilterConditionRequest {
    pub fn new(
        attribute: String,
        operator: crate::datadogV2::model::SavedFilterConditionOperator,
        value: Vec<String>,
    ) -> SavedFilterConditionRequest {
        SavedFilterConditionRequest {
            attribute,
            operator,
            saved_filter_id: None,
            value,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn saved_filter_id(mut self, value: Option<String>) -> Self {
        self.saved_filter_id = Some(value);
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

impl<'de> Deserialize<'de> for SavedFilterConditionRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SavedFilterConditionRequestVisitor;
        impl<'a> Visitor<'a> for SavedFilterConditionRequestVisitor {
            type Value = SavedFilterConditionRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attribute: Option<String> = None;
                let mut operator: Option<crate::datadogV2::model::SavedFilterConditionOperator> =
                    None;
                let mut saved_filter_id: Option<Option<String>> = None;
                let mut value: Option<Vec<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "attribute" => {
                            attribute = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "operator" => {
                            operator = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _operator) = operator {
                                match _operator {
                                    crate::datadogV2::model::SavedFilterConditionOperator::UnparsedObject(_operator) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "saved_filter_id" => {
                            saved_filter_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let attribute = attribute.ok_or_else(|| M::Error::missing_field("attribute"))?;
                let operator = operator.ok_or_else(|| M::Error::missing_field("operator"))?;
                let value = value.ok_or_else(|| M::Error::missing_field("value"))?;

                let content = SavedFilterConditionRequest {
                    attribute,
                    operator,
                    saved_filter_id,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SavedFilterConditionRequestVisitor)
    }
}
