// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a team handle remapping.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TeamRemappingAttributes {
    /// Timestamp when the remapping became active. Omitted when unset.
    #[serde(rename = "activated_at")]
    pub activated_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Timestamp when the remapping was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the user who created the remapping, if applicable. Omitted when unset.
    #[serde(rename = "created_by_id")]
    pub created_by_id: Option<uuid::Uuid>,
    /// Mechanism that created the remapping. Known values include `handle_change` (created automatically when a team handle changed) and `api` (created via API). New values may be added in the future; clients must accept unknown `created_via` values.
    #[serde(rename = "created_via")]
    pub created_via: String,
    /// Handle of the destination team at the time the remapping was created.
    #[serde(rename = "dest_handle_at_creation")]
    pub dest_handle_at_creation: String,
    /// Current handle of the destination team.
    #[serde(rename = "dest_team_handle")]
    pub dest_team_handle: String,
    /// UUID of the destination team that receives traffic for the source handle.
    #[serde(rename = "dest_team_id")]
    pub dest_team_id: uuid::Uuid,
    /// Timestamp when the remapping ended. Omitted for active remappings or when unset.
    #[serde(rename = "ended_at")]
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,
    /// UUID of the user who ended the remapping, if applicable. Omitted when unset.
    #[serde(rename = "ended_by_id")]
    pub ended_by_id: Option<uuid::Uuid>,
    /// Reason the remapping ended. Omitted while the remapping is active. Known values include `expired` (ended automatically when `expires_at` was reached), `reverted` (the destination team changed its handle back to `source_team_handle`), `dest_deleted` (the destination team was deleted), and `manual` (ended early via the end endpoint). New values may be added in the future; clients must accept unknown `ended_via` values.
    #[serde(rename = "ended_via")]
    pub ended_via: Option<String>,
    /// Timestamp when the remapping is scheduled to expire automatically. Omitted when unset.
    #[serde(rename = "expires_at")]
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Historical team handle being remapped to the destination team.
    #[serde(rename = "source_team_handle")]
    pub source_team_handle: String,
    /// UUID of the source team, if applicable. Omitted when unset.
    #[serde(rename = "source_team_id")]
    pub source_team_id: Option<uuid::Uuid>,
    /// Current lifecycle status of a team remapping. Internal pending remappings are never exposed.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::TeamRemappingStatus,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TeamRemappingAttributes {
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        created_via: String,
        dest_handle_at_creation: String,
        dest_team_handle: String,
        dest_team_id: uuid::Uuid,
        source_team_handle: String,
        status: crate::datadogV2::model::TeamRemappingStatus,
    ) -> TeamRemappingAttributes {
        TeamRemappingAttributes {
            activated_at: None,
            created_at,
            created_by_id: None,
            created_via,
            dest_handle_at_creation,
            dest_team_handle,
            dest_team_id,
            ended_at: None,
            ended_by_id: None,
            ended_via: None,
            expires_at: None,
            source_team_handle,
            source_team_id: None,
            status,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn activated_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.activated_at = Some(value);
        self
    }

    pub fn created_by_id(mut self, value: uuid::Uuid) -> Self {
        self.created_by_id = Some(value);
        self
    }

    pub fn ended_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.ended_at = Some(value);
        self
    }

    pub fn ended_by_id(mut self, value: uuid::Uuid) -> Self {
        self.ended_by_id = Some(value);
        self
    }

    pub fn ended_via(mut self, value: String) -> Self {
        self.ended_via = Some(value);
        self
    }

    pub fn expires_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn source_team_id(mut self, value: uuid::Uuid) -> Self {
        self.source_team_id = Some(value);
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

impl<'de> Deserialize<'de> for TeamRemappingAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TeamRemappingAttributesVisitor;
        impl<'a> Visitor<'a> for TeamRemappingAttributesVisitor {
            type Value = TeamRemappingAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut activated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut created_by_id: Option<uuid::Uuid> = None;
                let mut created_via: Option<String> = None;
                let mut dest_handle_at_creation: Option<String> = None;
                let mut dest_team_handle: Option<String> = None;
                let mut dest_team_id: Option<uuid::Uuid> = None;
                let mut ended_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut ended_by_id: Option<uuid::Uuid> = None;
                let mut ended_via: Option<String> = None;
                let mut expires_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut source_team_handle: Option<String> = None;
                let mut source_team_id: Option<uuid::Uuid> = None;
                let mut status: Option<crate::datadogV2::model::TeamRemappingStatus> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "activated_at" => {
                            if v.is_null() {
                                continue;
                            }
                            activated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_by_id" => {
                            if v.is_null() {
                                continue;
                            }
                            created_by_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_via" => {
                            created_via =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dest_handle_at_creation" => {
                            dest_handle_at_creation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dest_team_handle" => {
                            dest_team_handle =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dest_team_id" => {
                            dest_team_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ended_at" => {
                            if v.is_null() {
                                continue;
                            }
                            ended_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ended_by_id" => {
                            if v.is_null() {
                                continue;
                            }
                            ended_by_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ended_via" => {
                            if v.is_null() {
                                continue;
                            }
                            ended_via = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expires_at" => {
                            if v.is_null() {
                                continue;
                            }
                            expires_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_team_handle" => {
                            source_team_handle =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_team_id" => {
                            if v.is_null() {
                                continue;
                            }
                            source_team_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::TeamRemappingStatus::UnparsedObject(_status) => {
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
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let created_via =
                    created_via.ok_or_else(|| M::Error::missing_field("created_via"))?;
                let dest_handle_at_creation = dest_handle_at_creation
                    .ok_or_else(|| M::Error::missing_field("dest_handle_at_creation"))?;
                let dest_team_handle =
                    dest_team_handle.ok_or_else(|| M::Error::missing_field("dest_team_handle"))?;
                let dest_team_id =
                    dest_team_id.ok_or_else(|| M::Error::missing_field("dest_team_id"))?;
                let source_team_handle = source_team_handle
                    .ok_or_else(|| M::Error::missing_field("source_team_handle"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = TeamRemappingAttributes {
                    activated_at,
                    created_at,
                    created_by_id,
                    created_via,
                    dest_handle_at_creation,
                    dest_team_handle,
                    dest_team_id,
                    ended_at,
                    ended_by_id,
                    ended_via,
                    expires_at,
                    source_team_handle,
                    source_team_id,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TeamRemappingAttributesVisitor)
    }
}
