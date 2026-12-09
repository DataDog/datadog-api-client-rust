// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a situational knowledge entry.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityAgentSituationalKnowledgeAttributes {
    /// Optional data source scope for the entry (maximum 100 bytes).
    #[serde(
        rename = "applicable_datasource",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub applicable_datasource: Option<Option<String>>,
    /// Situational knowledge statement (maximum 1,000 bytes).
    #[serde(rename = "content")]
    pub content: String,
    /// Timestamp when the entry was created.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Optional `RFC3339` UTC expiration timestamp, or `null` if the entry never expires.
    #[serde(
        rename = "expires_at",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,
    /// Read-only provenance information for a learned situational knowledge entry, or `null` for manually authored entries.
    #[serde(
        rename = "provenance",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub provenance: Option<Option<crate::datadogV2::model::SecurityAgentKnowledgeProvenance>>,
    /// Lifecycle status of a situational knowledge entry: `enabled` (active during investigations),
    /// `disabled` (paused), or `pending_approval` (AI-suggested memory awaiting analyst review).
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
    /// Optional list of up to 20 tags (each up to 60 bytes).
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// Optional short title for the entry (maximum 200 bytes).
    #[serde(rename = "title", default, with = "::serde_with::rust::double_option")]
    pub title: Option<Option<String>>,
    /// Timestamp when the entry was last updated.
    #[serde(rename = "updated_at")]
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// UUID of the author of the latest version.
    #[serde(rename = "updated_by")]
    pub updated_by: String,
    /// Current monotonically increasing version number.
    #[serde(rename = "version")]
    pub version: i64,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityAgentSituationalKnowledgeAttributes {
    pub fn new(
        content: String,
        created_at: chrono::DateTime<chrono::Utc>,
        status: crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
        updated_at: chrono::DateTime<chrono::Utc>,
        updated_by: String,
        version: i64,
    ) -> SecurityAgentSituationalKnowledgeAttributes {
        SecurityAgentSituationalKnowledgeAttributes {
            applicable_datasource: None,
            content,
            created_at,
            expires_at: None,
            provenance: None,
            status,
            tags: None,
            title: None,
            updated_at,
            updated_by,
            version,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn applicable_datasource(mut self, value: Option<String>) -> Self {
        self.applicable_datasource = Some(value);
        self
    }

    pub fn expires_at(mut self, value: Option<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn provenance(
        mut self,
        value: Option<crate::datadogV2::model::SecurityAgentKnowledgeProvenance>,
    ) -> Self {
        self.provenance = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn title(mut self, value: Option<String>) -> Self {
        self.title = Some(value);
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

impl<'de> Deserialize<'de> for SecurityAgentSituationalKnowledgeAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityAgentSituationalKnowledgeAttributesVisitor;
        impl<'a> Visitor<'a> for SecurityAgentSituationalKnowledgeAttributesVisitor {
            type Value = SecurityAgentSituationalKnowledgeAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut applicable_datasource: Option<Option<String>> = None;
                let mut content: Option<String> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut expires_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut provenance: Option<
                    Option<crate::datadogV2::model::SecurityAgentKnowledgeProvenance>,
                > = None;
                let mut status: Option<
                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus,
                > = None;
                let mut tags: Option<Vec<String>> = None;
                let mut title: Option<Option<String>> = None;
                let mut updated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut updated_by: Option<String> = None;
                let mut version: Option<i64> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "applicable_datasource" => {
                            applicable_datasource =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "content" => {
                            content = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "expires_at" => {
                            expires_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "provenance" => {
                            provenance = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::SecurityAgentSituationalKnowledgeStatus::UnparsedObject(_status) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_at" => {
                            updated_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "updated_by" => {
                            updated_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "version" => {
                            version = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let content = content.ok_or_else(|| M::Error::missing_field("content"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;
                let updated_at = updated_at.ok_or_else(|| M::Error::missing_field("updated_at"))?;
                let updated_by = updated_by.ok_or_else(|| M::Error::missing_field("updated_by"))?;
                let version = version.ok_or_else(|| M::Error::missing_field("version"))?;

                let content = SecurityAgentSituationalKnowledgeAttributes {
                    applicable_datasource,
                    content,
                    created_at,
                    expires_at,
                    provenance,
                    status,
                    tags,
                    title,
                    updated_at,
                    updated_by,
                    version,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityAgentSituationalKnowledgeAttributesVisitor)
    }
}
