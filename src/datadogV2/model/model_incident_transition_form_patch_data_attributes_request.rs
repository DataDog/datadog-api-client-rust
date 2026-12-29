// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for updating an incident transition form.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentTransitionFormPatchDataAttributesRequest {
    /// The inputs shown on the form, in display order. A form can have at most 25 elements, and each object can appear only once.
    #[serde(rename = "elements")]
    pub elements: Option<Vec<crate::datadogV2::model::IncidentTransitionFormElement>>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentTransitionFormPatchDataAttributesRequest {
    pub fn new() -> IncidentTransitionFormPatchDataAttributesRequest {
        IncidentTransitionFormPatchDataAttributesRequest {
            elements: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn elements(
        mut self,
        value: Vec<crate::datadogV2::model::IncidentTransitionFormElement>,
    ) -> Self {
        self.elements = Some(value);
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

impl Default for IncidentTransitionFormPatchDataAttributesRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for IncidentTransitionFormPatchDataAttributesRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentTransitionFormPatchDataAttributesRequestVisitor;
        impl<'a> Visitor<'a> for IncidentTransitionFormPatchDataAttributesRequestVisitor {
            type Value = IncidentTransitionFormPatchDataAttributesRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut elements: Option<
                    Vec<crate::datadogV2::model::IncidentTransitionFormElement>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "elements" => {
                            if v.is_null() {
                                continue;
                            }
                            elements = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = IncidentTransitionFormPatchDataAttributesRequest {
                    elements,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentTransitionFormPatchDataAttributesRequestVisitor)
    }
}
