// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for updating a comment.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CaseUpdateCommentAttributes {
    /// UUIDs of attachments to link to the comment. The attachments must already be uploaded to the work item. Attachments already linked to the comment are preserved.
    #[serde(rename = "attachment_ids")]
    pub attachment_ids: Option<Vec<String>>,
    /// The updated comment message. Supports Markdown formatting. The maximum length is 20,000 characters.
    #[serde(rename = "comment")]
    pub comment: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CaseUpdateCommentAttributes {
    pub fn new(comment: String) -> CaseUpdateCommentAttributes {
        CaseUpdateCommentAttributes {
            attachment_ids: None,
            comment,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn attachment_ids(mut self, value: Vec<String>) -> Self {
        self.attachment_ids = Some(value);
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

impl<'de> Deserialize<'de> for CaseUpdateCommentAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CaseUpdateCommentAttributesVisitor;
        impl<'a> Visitor<'a> for CaseUpdateCommentAttributesVisitor {
            type Value = CaseUpdateCommentAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attachment_ids: Option<Vec<String>> = None;
                let mut comment: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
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
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let comment = comment.ok_or_else(|| M::Error::missing_field("comment"))?;

                let content = CaseUpdateCommentAttributes {
                    attachment_ids,
                    comment,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CaseUpdateCommentAttributesVisitor)
    }
}
