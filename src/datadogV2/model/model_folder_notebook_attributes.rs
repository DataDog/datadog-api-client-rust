// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Public notebook metadata returned when listing or including direct folder contents.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FolderNotebookAttributes {
    /// The user who created the notebook folder.
    #[serialize_always]
    #[serde(rename = "author")]
    pub author: Option<crate::datadogV2::model::FolderAuthor>,
    /// The notebook's last modification time, when available.
    #[serialize_always]
    #[serde(rename = "modified_at")]
    pub modified_at: Option<chrono::DateTime<chrono::Utc>>,
    /// The notebook type.
    #[serialize_always]
    #[serde(rename = "notebook_type")]
    pub notebook_type: Option<String>,
    /// Tags associated with a notebook in a folder.
    #[serialize_always]
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// The notebook title, when visible.
    #[serialize_always]
    #[serde(rename = "title")]
    pub title: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FolderNotebookAttributes {
    pub fn new(
        author: Option<crate::datadogV2::model::FolderAuthor>,
        modified_at: Option<chrono::DateTime<chrono::Utc>>,
        notebook_type: Option<String>,
        tags: Option<Vec<String>>,
        title: Option<String>,
    ) -> FolderNotebookAttributes {
        FolderNotebookAttributes {
            author,
            modified_at,
            notebook_type,
            tags,
            title,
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

impl<'de> Deserialize<'de> for FolderNotebookAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FolderNotebookAttributesVisitor;
        impl<'a> Visitor<'a> for FolderNotebookAttributesVisitor {
            type Value = FolderNotebookAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut author: Option<Option<crate::datadogV2::model::FolderAuthor>> = None;
                let mut modified_at: Option<Option<chrono::DateTime<chrono::Utc>>> = None;
                let mut notebook_type: Option<Option<String>> = None;
                let mut tags: Option<Option<Vec<String>>> = None;
                let mut title: Option<Option<String>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "author" => {
                            author = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notebook_type" => {
                            notebook_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let author = author.ok_or_else(|| M::Error::missing_field("author"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let notebook_type =
                    notebook_type.ok_or_else(|| M::Error::missing_field("notebook_type"))?;
                let tags = tags.ok_or_else(|| M::Error::missing_field("tags"))?;
                let title = title.ok_or_else(|| M::Error::missing_field("title"))?;

                let content = FolderNotebookAttributes {
                    author,
                    modified_at,
                    notebook_type,
                    tags,
                    title,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FolderNotebookAttributesVisitor)
    }
}
