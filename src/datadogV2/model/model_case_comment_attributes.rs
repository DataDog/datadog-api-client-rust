// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Work item comment attributes
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CaseCommentAttributes {
    /// Client-specific key-value metadata to store on the created timeline cell.
    #[serde(rename = "action_metadata")]
    pub action_metadata: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// UUIDs of attachments to link to the comment. The attachments must already be uploaded to the work item.
    #[serde(rename = "attachment_ids")]
    pub attachment_ids: Option<Vec<String>>,
    /// The comment message. Supports Markdown formatting. The maximum length is 20,000 characters.
    #[serde(rename = "comment")]
    pub comment: String,
    /// UUIDs of users mentioned in the comment.
    #[serde(rename = "mentioned_users_uuids")]
    pub mentioned_users_uuids: Option<Vec<String>>,
    /// The UUID of the root timeline cell to reply to. Omit to post a top-level comment. If the target cell's `can_reply` value is `false`, the request returns a `400` error.
    #[serde(rename = "parent_cell_id")]
    pub parent_cell_id: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CaseCommentAttributes {
    pub fn new(comment: String) -> CaseCommentAttributes {
        CaseCommentAttributes {
            action_metadata: None,
            attachment_ids: None,
            comment,
            mentioned_users_uuids: None,
            parent_cell_id: None,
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

    pub fn attachment_ids(mut self, value: Vec<String>) -> Self {
        self.attachment_ids = Some(value);
        self
    }

    pub fn mentioned_users_uuids(mut self, value: Vec<String>) -> Self {
        self.mentioned_users_uuids = Some(value);
        self
    }

    pub fn parent_cell_id(mut self, value: String) -> Self {
        self.parent_cell_id = Some(value);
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

impl<'de> Deserialize<'de> for CaseCommentAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CaseCommentAttributesVisitor;
        impl<'a> Visitor<'a> for CaseCommentAttributesVisitor {
            type Value = CaseCommentAttributes;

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
                let mut attachment_ids: Option<Vec<String>> = None;
                let mut comment: Option<String> = None;
                let mut mentioned_users_uuids: Option<Vec<String>> = None;
                let mut parent_cell_id: Option<String> = None;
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
                        "attachment_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            attachment_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "comment" => {
                            comment = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "mentioned_users_uuids" => {
                            if v.is_null() {
                                continue;
                            }
                            mentioned_users_uuids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "parent_cell_id" => {
                            if v.is_null() {
                                continue;
                            }
                            parent_cell_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let comment = comment.ok_or_else(|| M::Error::missing_field("comment"))?;

                let content = CaseCommentAttributes {
                    action_metadata,
                    attachment_ids,
                    comment,
                    mentioned_users_uuids,
                    parent_cell_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CaseCommentAttributesVisitor)
    }
}
