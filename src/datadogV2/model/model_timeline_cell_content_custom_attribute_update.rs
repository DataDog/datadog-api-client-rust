// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The content of a `CUSTOM_ATTRIBUTE_UPDATED` timeline cell.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TimelineCellContentCustomAttributeUpdate {
    /// The value of the custom attribute after the change.
    #[serde(rename = "current")]
    pub current: Option<serde_json::Value>,
    /// The display name of the custom attribute that changed.
    #[serde(rename = "display_name")]
    pub display_name: String,
    /// Whether the custom attribute holds multiple values.
    #[serde(rename = "is_multi")]
    pub is_multi: Option<bool>,
    /// The value of the custom attribute before the change.
    #[serde(rename = "previous")]
    pub previous: Option<serde_json::Value>,
    /// The type of the custom attribute, for example `TEXT`, `NUMBER`, `SELECT`, `USER`, `URL` or `DATE`.
    #[serde(rename = "type")]
    pub type_: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TimelineCellContentCustomAttributeUpdate {
    pub fn new(display_name: String) -> TimelineCellContentCustomAttributeUpdate {
        TimelineCellContentCustomAttributeUpdate {
            current: None,
            display_name,
            is_multi: None,
            previous: None,
            type_: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn current(mut self, value: serde_json::Value) -> Self {
        self.current = Some(value);
        self
    }

    pub fn is_multi(mut self, value: bool) -> Self {
        self.is_multi = Some(value);
        self
    }

    pub fn previous(mut self, value: serde_json::Value) -> Self {
        self.previous = Some(value);
        self
    }

    pub fn type_(mut self, value: String) -> Self {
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

impl<'de> Deserialize<'de> for TimelineCellContentCustomAttributeUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TimelineCellContentCustomAttributeUpdateVisitor;
        impl<'a> Visitor<'a> for TimelineCellContentCustomAttributeUpdateVisitor {
            type Value = TimelineCellContentCustomAttributeUpdate;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut current: Option<serde_json::Value> = None;
                let mut display_name: Option<String> = None;
                let mut is_multi: Option<bool> = None;
                let mut previous: Option<serde_json::Value> = None;
                let mut type_: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "current" => {
                            if v.is_null() {
                                continue;
                            }
                            current = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "display_name" => {
                            display_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "is_multi" => {
                            if v.is_null() {
                                continue;
                            }
                            is_multi = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "previous" => {
                            if v.is_null() {
                                continue;
                            }
                            previous = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            if v.is_null() {
                                continue;
                            }
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let display_name =
                    display_name.ok_or_else(|| M::Error::missing_field("display_name"))?;

                let content = TimelineCellContentCustomAttributeUpdate {
                    current,
                    display_name,
                    is_multi,
                    previous,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TimelineCellContentCustomAttributeUpdateVisitor)
    }
}
