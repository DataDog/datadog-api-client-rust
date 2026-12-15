// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The GeoIP processing attributes to change. Omitted attributes are left unchanged.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RUMGeoIPProcessingUpdateAttributes {
    /// If `true`, the geolocation attributes derived from the client IP are dropped from collected events.
    #[serde(rename = "remove_geo")]
    pub remove_geo: Option<bool>,
    /// If `true`, the client IP is dropped from collected events.
    #[serde(rename = "remove_ip")]
    pub remove_ip: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RUMGeoIPProcessingUpdateAttributes {
    pub fn new() -> RUMGeoIPProcessingUpdateAttributes {
        RUMGeoIPProcessingUpdateAttributes {
            remove_geo: None,
            remove_ip: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn remove_geo(mut self, value: bool) -> Self {
        self.remove_geo = Some(value);
        self
    }

    pub fn remove_ip(mut self, value: bool) -> Self {
        self.remove_ip = Some(value);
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

impl Default for RUMGeoIPProcessingUpdateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for RUMGeoIPProcessingUpdateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RUMGeoIPProcessingUpdateAttributesVisitor;
        impl<'a> Visitor<'a> for RUMGeoIPProcessingUpdateAttributesVisitor {
            type Value = RUMGeoIPProcessingUpdateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut remove_geo: Option<bool> = None;
                let mut remove_ip: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "remove_geo" => {
                            if v.is_null() {
                                continue;
                            }
                            remove_geo = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "remove_ip" => {
                            if v.is_null() {
                                continue;
                            }
                            remove_ip = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = RUMGeoIPProcessingUpdateAttributes {
                    remove_geo,
                    remove_ip,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RUMGeoIPProcessingUpdateAttributesVisitor)
    }
}
