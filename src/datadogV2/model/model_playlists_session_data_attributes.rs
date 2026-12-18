// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a session within a playlist, including the session event data and its replay track.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlaylistsSessionDataAttributes {
    /// Raw event data associated with the replay session.
    #[serde(rename = "session_event")]
    pub session_event: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Track the session was recorded on: `replay`, `rum`, or `prodlytics`. Sessions added without `data_source` are on `replay`.
    #[serde(rename = "track")]
    pub track: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl PlaylistsSessionDataAttributes {
    pub fn new() -> PlaylistsSessionDataAttributes {
        PlaylistsSessionDataAttributes {
            session_event: None,
            track: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn session_event(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.session_event = Some(value);
        self
    }

    pub fn track(mut self, value: String) -> Self {
        self.track = Some(value);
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

impl Default for PlaylistsSessionDataAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for PlaylistsSessionDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct PlaylistsSessionDataAttributesVisitor;
        impl<'a> Visitor<'a> for PlaylistsSessionDataAttributesVisitor {
            type Value = PlaylistsSessionDataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut session_event: Option<
                    std::collections::BTreeMap<String, serde_json::Value>,
                > = None;
                let mut track: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "session_event" => {
                            if v.is_null() {
                                continue;
                            }
                            session_event =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "track" => {
                            if v.is_null() {
                                continue;
                            }
                            track = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = PlaylistsSessionDataAttributes {
                    session_event,
                    track,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(PlaylistsSessionDataAttributesVisitor)
    }
}
