// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A saved resource the caller can view and how deletion will affect it.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AiGatewayDeletionEffect {
    /// Change applied to the affected resource on confirmation.
    #[serde(rename = "action")]
    pub action: crate::datadogV2::model::AiGatewayDeletionEffectAction,
    /// Explanation of the change.
    #[serde(rename = "detail")]
    pub detail: String,
    /// Resource link identifier. Routes use their slug.
    #[serde(rename = "id")]
    pub id: String,
    /// Kind of resource affected by deletion.
    #[serde(rename = "kind")]
    pub kind: crate::datadogV2::model::AiGatewayDeletionEffectKind,
    /// Display label.
    #[serde(rename = "name")]
    pub name: String,
    /// Stable numeric identifier for looking up a visible route's editors.
    #[serde(rename = "resource_id")]
    pub resource_id: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl AiGatewayDeletionEffect {
    pub fn new(
        action: crate::datadogV2::model::AiGatewayDeletionEffectAction,
        detail: String,
        id: String,
        kind: crate::datadogV2::model::AiGatewayDeletionEffectKind,
        name: String,
    ) -> AiGatewayDeletionEffect {
        AiGatewayDeletionEffect {
            action,
            detail,
            id,
            kind,
            name,
            resource_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn resource_id(mut self, value: String) -> Self {
        self.resource_id = Some(value);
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

impl<'de> Deserialize<'de> for AiGatewayDeletionEffect {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct AiGatewayDeletionEffectVisitor;
        impl<'a> Visitor<'a> for AiGatewayDeletionEffectVisitor {
            type Value = AiGatewayDeletionEffect;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut action: Option<crate::datadogV2::model::AiGatewayDeletionEffectAction> =
                    None;
                let mut detail: Option<String> = None;
                let mut id: Option<String> = None;
                let mut kind: Option<crate::datadogV2::model::AiGatewayDeletionEffectKind> = None;
                let mut name: Option<String> = None;
                let mut resource_id: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "action" => {
                            action = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _action) = action {
                                match _action {
                                    crate::datadogV2::model::AiGatewayDeletionEffectAction::UnparsedObject(_action) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "detail" => {
                            detail = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "kind" => {
                            kind = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _kind) = kind {
                                match _kind {
                                    crate::datadogV2::model::AiGatewayDeletionEffectKind::UnparsedObject(_kind) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_id" => {
                            if v.is_null() {
                                continue;
                            }
                            resource_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let action = action.ok_or_else(|| M::Error::missing_field("action"))?;
                let detail = detail.ok_or_else(|| M::Error::missing_field("detail"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let kind = kind.ok_or_else(|| M::Error::missing_field("kind"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;

                let content = AiGatewayDeletionEffect {
                    action,
                    detail,
                    id,
                    kind,
                    name,
                    resource_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(AiGatewayDeletionEffectVisitor)
    }
}
