// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Notebook folder metadata.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FolderAttributes {
    /// The user who created the notebook folder.
    #[serialize_always]
    #[serde(rename = "author")]
    pub author: Option<crate::datadogV2::model::FolderAuthor>,
    /// The UUID of the user who created the notebook folder.
    #[serde(rename = "author_id")]
    pub author_id: uuid::Uuid,
    /// Notebook folder ancestors ordered from the root folder to the immediate parent.
    #[serde(rename = "breadcrumbs")]
    pub breadcrumbs: Vec<crate::datadogV2::model::FolderBreadcrumb>,
    /// The notebook folder creation time.
    #[serde(rename = "created_at")]
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Optional freeform text describing the notebook folder.
    #[serialize_always]
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// The number of active nested notebook folders.
    #[serde(rename = "folder_count")]
    pub folder_count: i64,
    /// Whether the requesting user has favorited the notebook folder.
    #[serde(rename = "is_favorited")]
    pub is_favorited: bool,
    /// The notebook folder last modification time.
    #[serde(rename = "modified_at")]
    pub modified_at: chrono::DateTime<chrono::Utc>,
    /// The notebook folder display name.
    #[serde(rename = "name")]
    pub name: String,
    /// The non-negative count of notebooks visible to the requesting user. Mutation responses can return null
    /// when the operation does not hydrate authorization-aware counts.
    #[serialize_always]
    #[serde(rename = "notebook_count")]
    pub notebook_count: Option<i64>,
    /// A saved query associated with a notebook folder.
    #[serialize_always]
    #[serde(rename = "query")]
    pub query: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// The root ancestor UUID, or null when this notebook folder is a root.
    #[serialize_always]
    #[serde(rename = "root_folder_id")]
    pub root_folder_id: Option<uuid::Uuid>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FolderAttributes {
    pub fn new(
        author: Option<crate::datadogV2::model::FolderAuthor>,
        author_id: uuid::Uuid,
        breadcrumbs: Vec<crate::datadogV2::model::FolderBreadcrumb>,
        created_at: chrono::DateTime<chrono::Utc>,
        description: Option<String>,
        folder_count: i64,
        is_favorited: bool,
        modified_at: chrono::DateTime<chrono::Utc>,
        name: String,
        notebook_count: Option<i64>,
        query: Option<std::collections::BTreeMap<String, serde_json::Value>>,
        root_folder_id: Option<uuid::Uuid>,
    ) -> FolderAttributes {
        FolderAttributes {
            author,
            author_id,
            breadcrumbs,
            created_at,
            description,
            folder_count,
            is_favorited,
            modified_at,
            name,
            notebook_count,
            query,
            root_folder_id,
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

impl<'de> Deserialize<'de> for FolderAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FolderAttributesVisitor;
        impl<'a> Visitor<'a> for FolderAttributesVisitor {
            type Value = FolderAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut author: Option<Option<crate::datadogV2::model::FolderAuthor>> = None;
                let mut author_id: Option<uuid::Uuid> = None;
                let mut breadcrumbs: Option<Vec<crate::datadogV2::model::FolderBreadcrumb>> = None;
                let mut created_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut description: Option<Option<String>> = None;
                let mut folder_count: Option<i64> = None;
                let mut is_favorited: Option<bool> = None;
                let mut modified_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut name: Option<String> = None;
                let mut notebook_count: Option<Option<i64>> = None;
                let mut query: Option<
                    Option<std::collections::BTreeMap<String, serde_json::Value>>,
                > = None;
                let mut root_folder_id: Option<Option<uuid::Uuid>> = None;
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
                        "author_id" => {
                            author_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "breadcrumbs" => {
                            breadcrumbs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "created_at" => {
                            created_at = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "folder_count" => {
                            folder_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_favorited" => {
                            is_favorited =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "modified_at" => {
                            modified_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notebook_count" => {
                            notebook_count =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "root_folder_id" => {
                            root_folder_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let author = author.ok_or_else(|| M::Error::missing_field("author"))?;
                let author_id = author_id.ok_or_else(|| M::Error::missing_field("author_id"))?;
                let breadcrumbs =
                    breadcrumbs.ok_or_else(|| M::Error::missing_field("breadcrumbs"))?;
                let created_at = created_at.ok_or_else(|| M::Error::missing_field("created_at"))?;
                let description =
                    description.ok_or_else(|| M::Error::missing_field("description"))?;
                let folder_count =
                    folder_count.ok_or_else(|| M::Error::missing_field("folder_count"))?;
                let is_favorited =
                    is_favorited.ok_or_else(|| M::Error::missing_field("is_favorited"))?;
                let modified_at =
                    modified_at.ok_or_else(|| M::Error::missing_field("modified_at"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let notebook_count =
                    notebook_count.ok_or_else(|| M::Error::missing_field("notebook_count"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let root_folder_id =
                    root_folder_id.ok_or_else(|| M::Error::missing_field("root_folder_id"))?;

                let content = FolderAttributes {
                    author,
                    author_id,
                    breadcrumbs,
                    created_at,
                    description,
                    folder_count,
                    is_favorited,
                    modified_at,
                    name,
                    notebook_count,
                    query,
                    root_folder_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FolderAttributesVisitor)
    }
}
