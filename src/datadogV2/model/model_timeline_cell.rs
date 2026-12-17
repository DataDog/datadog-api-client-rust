// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a timeline cell, representing a single event in a work item's chronological activity log (for example, a comment, status change, or assignment update).
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TimelineCell {
    /// Optional client-specific metadata attached when the timeline cell was created.
    #[serde(rename = "action_metadata")]
    pub action_metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// The author of the timeline cell. Currently only user authors are supported.
    #[serde(rename = "author")]
    pub author: Option<crate::datadogV2::model::TimelineCellAuthor>,
    /// Whether replies can be posted to this timeline cell using `parent_cell_id`.
    #[serde(rename = "can_reply")]
    pub can_reply: Option<bool>,
    /// The content payload of a timeline cell, varying by cell type. Cell types without a typed payload do not match any of these schemas, so strictly typed clients receive their `cell_content` unparsed.
    #[serde(rename = "cell_content")]
    pub cell_content: Option<crate::datadogV2::model::TimelineCellContent>,
    /// Timestamp of when the cell was created
    #[serde(rename = "created_at")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    /// Timestamp of when the cell was deleted
    #[serde(rename = "deleted_at")]
    pub deleted_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The UUID of the user who deleted the cell.
    #[serde(rename = "deleted_by")]
    pub deleted_by: Option<String>,
    /// Timestamp of when the cell was last modified
    #[serde(rename = "modified_at")]
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The UUID of the root timeline cell this cell replies to. Omitted for root cells.
    #[serde(rename = "parent_cell_id")]
    pub parent_cell_id: Option<String>,
    /// The number of active direct replies to this root timeline cell. Always 0 for reply cells.
    #[serde(rename = "reply_count")]
    pub reply_count: Option<i64>,
    /// The type of the timeline event. `COMMENT` cells carry a comment message, `CASE_CREATED` the work item's initial fields, `CASE_LIFECYCLE` a status change, `ATTRIBUTE_UPDATE` and `CUSTOM_ATTRIBUTE_UPDATED` a field change. The other types have no typed content, so strictly typed clients receive their `cell_content` unparsed.
    #[serde(rename = "type")]
    pub type_: Option<crate::datadogV2::model::TimelineCellType>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TimelineCell {
    pub fn new() -> TimelineCell {
        TimelineCell {
            action_metadata: None,
            author: None,
            can_reply: None,
            cell_content: None,
            created_at: None,
            deleted_at: None,
            deleted_by: None,
            modified_at: None,
            parent_cell_id: None,
            reply_count: None,
            type_: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn action_metadata(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.action_metadata = Some(value);
        self
    }

    pub fn author(mut self, value: crate::datadogV2::model::TimelineCellAuthor) -> Self {
        self.author = Some(value);
        self
    }

    pub fn can_reply(mut self, value: bool) -> Self {
        self.can_reply = Some(value);
        self
    }

    pub fn cell_content(mut self, value: crate::datadogV2::model::TimelineCellContent) -> Self {
        self.cell_content = Some(value);
        self
    }

    pub fn created_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn deleted_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.deleted_at = Some(value);
        self
    }

    pub fn deleted_by(mut self, value: String) -> Self {
        self.deleted_by = Some(value);
        self
    }

    pub fn modified_at(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.modified_at = Some(value);
        self
    }

    pub fn parent_cell_id(mut self, value: String) -> Self {
        self.parent_cell_id = Some(value);
        self
    }

    pub fn reply_count(mut self, value: i64) -> Self {
        self.reply_count = Some(value);
        self
    }

    pub fn type_(mut self, value: crate::datadogV2::model::TimelineCellType) -> Self {
        self.type_ = Some(value);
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

impl Default for TimelineCell {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for TimelineCell {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TimelineCellVisitor;
        impl<'a> Visitor<'a> for TimelineCellVisitor {
            type Value = TimelineCell;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action_metadata: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut author: Option<crate::datadogV2::model::TimelineCellAuthor> = None;
                let mut can_reply: Option<bool> = None;
                let mut cell_content: Option<crate::datadogV2::model::TimelineCellContent> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut deleted_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut deleted_by: Option<String> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut parent_cell_id: Option<String> = None;
                let mut reply_count: Option<i64> = None;
                let mut type_: Option<crate::datadogV2::model::TimelineCellType> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "action_metadata" => {
                            if v.is_null() {
                                continue;
                            }
                            action_metadata =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "author" => {
                            if v.is_null() {
                                continue;
                            }
                            author = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _author) = author {
                                match _author {
                                    crate::datadogV2::model::TimelineCellAuthor::UnparsedObject(
                                        _author,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "can_reply" => {
                            if v.is_null() {
                                continue;
                            }
                            can_reply = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "cell_content" => {
                            if v.is_null() {
                                continue;
                            }
                            cell_content =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _cell_content) = cell_content {
                                match _cell_content {
                                    crate::datadogV2::model::TimelineCellContent::UnparsedObject(_cell_content) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "created_at" => {
                            if v.is_null() {
                                continue;
                            }
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deleted_at" => {
                            if v.is_null() {
                                continue;
                            }
                            deleted_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "deleted_by" => {
                            if v.is_null() {
                                continue;
                            }
                            deleted_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            if v.is_null() {
                                continue;
                            }
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "parent_cell_id" => {
                            if v.is_null() {
                                continue;
                            }
                            parent_cell_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "reply_count" => {
                            if v.is_null() {
                                continue;
                            }
                            reply_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            if v.is_null() {
                                continue;
                            }
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::TimelineCellType::UnparsedObject(
                                        _type_,
                                    ) => {
                                        _unparsed = true;
                                    }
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

                let content = TimelineCell {
                    action_metadata,
                    author,
                    can_reply,
                    cell_content,
                    created_at,
                    deleted_at,
                    deleted_by,
                    modified_at,
                    parent_cell_id,
                    reply_count,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TimelineCellVisitor)
    }
}
