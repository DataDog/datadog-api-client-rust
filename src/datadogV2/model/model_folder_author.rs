// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The user who created the notebook folder.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FolderAuthor {
    /// Whether the user is disabled.
    #[serialize_always]
    #[serde(rename = "disabled")]
    pub disabled: Option<bool>,
    /// The user's email address.
    #[serialize_always]
    #[serde(rename = "email")]
    pub email: Option<String>,
    /// The user's handle.
    #[serialize_always]
    #[serde(rename = "handle")]
    pub handle: Option<String>,
    /// The URL of the user's icon.
    #[serialize_always]
    #[serde(rename = "icon")]
    pub icon: Option<String>,
    /// The numeric user ID.
    #[serialize_always]
    #[serde(rename = "id")]
    pub id: Option<i64>,
    /// The user's display name.
    #[serialize_always]
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// The user's title.
    #[serialize_always]
    #[serde(rename = "title")]
    pub title: Option<String>,
    /// The user UUID.
    #[serialize_always]
    #[serde(rename = "uuid")]
    pub uuid: Option<uuid::Uuid>,
    /// Whether the user is verified.
    #[serialize_always]
    #[serde(rename = "verified")]
    pub verified: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FolderAuthor {
    pub fn new(
        disabled: Option<bool>,
        email: Option<String>,
        handle: Option<String>,
        icon: Option<String>,
        id: Option<i64>,
        name: Option<String>,
        title: Option<String>,
        uuid: Option<uuid::Uuid>,
        verified: Option<bool>,
    ) -> FolderAuthor {
        FolderAuthor {
            disabled,
            email,
            handle,
            icon,
            id,
            name,
            title,
            uuid,
            verified,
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

impl<'de> Deserialize<'de> for FolderAuthor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FolderAuthorVisitor;
        impl<'a> Visitor<'a> for FolderAuthorVisitor {
            type Value = FolderAuthor;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut disabled: Option<Option<bool>> = None;
                let mut email: Option<Option<String>> = None;
                let mut handle: Option<Option<String>> = None;
                let mut icon: Option<Option<String>> = None;
                let mut id: Option<Option<i64>> = None;
                let mut name: Option<Option<String>> = None;
                let mut title: Option<Option<String>> = None;
                let mut uuid: Option<Option<uuid::Uuid>> = None;
                let mut verified: Option<Option<bool>> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "disabled" => {
                            disabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "email" => {
                            email = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "handle" => {
                            handle = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "icon" => {
                            icon = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "uuid" => {
                            uuid = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "verified" => {
                            verified = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let disabled = disabled.ok_or_else(|| M::Error::missing_field("disabled"))?;
                let email = email.ok_or_else(|| M::Error::missing_field("email"))?;
                let handle = handle.ok_or_else(|| M::Error::missing_field("handle"))?;
                let icon = icon.ok_or_else(|| M::Error::missing_field("icon"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let title = title.ok_or_else(|| M::Error::missing_field("title"))?;
                let uuid = uuid.ok_or_else(|| M::Error::missing_field("uuid"))?;
                let verified = verified.ok_or_else(|| M::Error::missing_field("verified"))?;

                let content = FolderAuthor {
                    disabled,
                    email,
                    handle,
                    icon,
                    id,
                    name,
                    title,
                    uuid,
                    verified,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FolderAuthorVisitor)
    }
}
