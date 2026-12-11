// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The content of a `CASE_LIFECYCLE` timeline cell. A `field` of `status_name` is a status change.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TimelineCellContentLifecycle {
    /// The lifecycle field that changed, for example `status_name`.
    #[serde(rename = "field")]
    pub field: String,
    /// The name of the maintenance window that caused the change, if any.
    #[serde(rename = "maintenance_window_name")]
    pub maintenance_window_name: Option<String>,
    /// The new value of the field.
    #[serde(rename = "value")]
    pub value: serde_json::Value,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TimelineCellContentLifecycle {
    pub fn new(field: String, value: serde_json::Value) -> TimelineCellContentLifecycle {
        TimelineCellContentLifecycle {
            field,
            maintenance_window_name: None,
            value,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn maintenance_window_name(mut self, value: String) -> Self {
        self.maintenance_window_name = Some(value);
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

impl<'de> Deserialize<'de> for TimelineCellContentLifecycle {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TimelineCellContentLifecycleVisitor;
        impl<'a> Visitor<'a> for TimelineCellContentLifecycleVisitor {
            type Value = TimelineCellContentLifecycle;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut field: Option<String> = None;
                let mut maintenance_window_name: Option<String> = None;
                let mut value: Option<serde_json::Value> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "field" => {
                            field = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "maintenance_window_name" => {
                            if v.is_null() {
                                continue;
                            }
                            maintenance_window_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "value" => {
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let field = field.ok_or_else(|| M::Error::missing_field("field"))?;
                let value = value.ok_or_else(|| M::Error::missing_field("value"))?;

                let content = TimelineCellContentLifecycle {
                    field,
                    maintenance_window_name,
                    value,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TimelineCellContentLifecycleVisitor)
    }
}
