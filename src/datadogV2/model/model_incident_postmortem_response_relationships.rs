// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Relationships of an incident postmortem.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentPostmortemResponseRelationships {
    /// Relationship to incident.
    #[serde(rename = "incident")]
    pub incident: crate::datadogV2::model::RelationshipToIncident,
    /// Relationship to user.
    #[serde(rename = "last_modified_by_user")]
    pub last_modified_by_user: crate::datadogV2::model::RelationshipToUser,
    /// Relationship to the incident responder who owns the postmortem.
    #[serde(rename = "postmortem_owner_responder")]
    pub postmortem_owner_responder:
        crate::datadogV2::model::IncidentPostmortemOwnerResponderRelationship,
    /// Relationship to user.
    #[serialize_always]
    #[serde(rename = "postmortem_owner_user")]
    pub postmortem_owner_user: Option<crate::datadogV2::model::NullableRelationshipToUser>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentPostmortemResponseRelationships {
    pub fn new(
        incident: crate::datadogV2::model::RelationshipToIncident,
        last_modified_by_user: crate::datadogV2::model::RelationshipToUser,
        postmortem_owner_responder: crate::datadogV2::model::IncidentPostmortemOwnerResponderRelationship,
        postmortem_owner_user: Option<crate::datadogV2::model::NullableRelationshipToUser>,
    ) -> IncidentPostmortemResponseRelationships {
        IncidentPostmortemResponseRelationships {
            incident,
            last_modified_by_user,
            postmortem_owner_responder,
            postmortem_owner_user,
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

impl<'de> Deserialize<'de> for IncidentPostmortemResponseRelationships {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentPostmortemResponseRelationshipsVisitor;
        impl<'a> Visitor<'a> for IncidentPostmortemResponseRelationshipsVisitor {
            type Value = IncidentPostmortemResponseRelationships;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut incident: Option<crate::datadogV2::model::RelationshipToIncident> = None;
                let mut last_modified_by_user: Option<crate::datadogV2::model::RelationshipToUser> =
                    None;
                let mut postmortem_owner_responder: Option<
                    crate::datadogV2::model::IncidentPostmortemOwnerResponderRelationship,
                > = None;
                let mut postmortem_owner_user: Option<
                    Option<crate::datadogV2::model::NullableRelationshipToUser>,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "incident" => {
                            incident = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "last_modified_by_user" => {
                            last_modified_by_user =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "postmortem_owner_responder" => {
                            postmortem_owner_responder =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "postmortem_owner_user" => {
                            postmortem_owner_user =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let incident = incident.ok_or_else(|| M::Error::missing_field("incident"))?;
                let last_modified_by_user = last_modified_by_user
                    .ok_or_else(|| M::Error::missing_field("last_modified_by_user"))?;
                let postmortem_owner_responder = postmortem_owner_responder
                    .ok_or_else(|| M::Error::missing_field("postmortem_owner_responder"))?;
                let postmortem_owner_user = postmortem_owner_user
                    .ok_or_else(|| M::Error::missing_field("postmortem_owner_user"))?;

                let content = IncidentPostmortemResponseRelationships {
                    incident,
                    last_modified_by_user,
                    postmortem_owner_responder,
                    postmortem_owner_user,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentPostmortemResponseRelationshipsVisitor)
    }
}
