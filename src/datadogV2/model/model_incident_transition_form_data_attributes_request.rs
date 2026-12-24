// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for creating an incident transition form.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentTransitionFormDataAttributesRequest {
    /// The inputs shown on the form, in display order. A form can have at most 25 elements, and each object can appear only once.
    #[serde(rename = "elements")]
    pub elements: Vec<crate::datadogV2::model::IncidentTransitionFormElement>,
    /// The incident status that shows the form when an incident moves to it. Must be one of the statuses of the incident type, and each status can have only one form.
    #[serde(rename = "incident_state")]
    pub incident_state: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentTransitionFormDataAttributesRequest {
    pub fn new(
        elements: Vec<crate::datadogV2::model::IncidentTransitionFormElement>,
        incident_state: String,
    ) -> IncidentTransitionFormDataAttributesRequest {
        IncidentTransitionFormDataAttributesRequest {
            elements,
            incident_state,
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

impl<'de> Deserialize<'de> for IncidentTransitionFormDataAttributesRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentTransitionFormDataAttributesRequestVisitor;
        impl<'a> Visitor<'a> for IncidentTransitionFormDataAttributesRequestVisitor {
            type Value = IncidentTransitionFormDataAttributesRequest;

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
                let mut incident_state: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "elements" => {
                            elements = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "incident_state" => {
                            incident_state =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let elements = elements.ok_or_else(|| M::Error::missing_field("elements"))?;
                let incident_state =
                    incident_state.ok_or_else(|| M::Error::missing_field("incident_state"))?;

                let content = IncidentTransitionFormDataAttributesRequest {
                    elements,
                    incident_state,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentTransitionFormDataAttributesRequestVisitor)
    }
}
