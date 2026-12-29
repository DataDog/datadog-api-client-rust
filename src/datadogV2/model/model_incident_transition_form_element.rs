// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// An input that responders are prompted to fill in when the form is shown.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentTransitionFormElement {
    /// The kind of input the form element asks for. `user_defined_field` asks for the value of an incident field; `responder_role` asks for a responder to fill a role.
    #[serde(rename = "element_type")]
    pub element_type: crate::datadogV2::model::IncidentTransitionFormElementType,
    /// The ID of the object the element refers to: the ID of a user-defined field of the same incident type for `user_defined_field` elements, or the ID of a user-defined or reserved role for `responder_role` elements. Reserved fields such as `state` cannot be used.
    #[serde(rename = "object_id")]
    pub object_id: String,
    /// Whether responders must fill in the element before changing the incident status.
    #[serde(rename = "required")]
    pub required: bool,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentTransitionFormElement {
    pub fn new(
        element_type: crate::datadogV2::model::IncidentTransitionFormElementType,
        object_id: String,
        required: bool,
    ) -> IncidentTransitionFormElement {
        IncidentTransitionFormElement {
            element_type,
            object_id,
            required,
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

impl<'de> Deserialize<'de> for IncidentTransitionFormElement {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentTransitionFormElementVisitor;
        impl<'a> Visitor<'a> for IncidentTransitionFormElementVisitor {
            type Value = IncidentTransitionFormElement;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut element_type: Option<
                    crate::datadogV2::model::IncidentTransitionFormElementType,
                > = None;
                let mut object_id: Option<String> = None;
                let mut required: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "element_type" => {
                            element_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _element_type) = element_type {
                                match _element_type {
                                    crate::datadogV2::model::IncidentTransitionFormElementType::UnparsedObject(_element_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "object_id" => {
                            object_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "required" => {
                            required = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let element_type =
                    element_type.ok_or_else(|| M::Error::missing_field("element_type"))?;
                let object_id = object_id.ok_or_else(|| M::Error::missing_field("object_id"))?;
                let required = required.ok_or_else(|| M::Error::missing_field("required"))?;

                let content = IncidentTransitionFormElement {
                    element_type,
                    object_id,
                    required,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentTransitionFormElementVisitor)
    }
}
