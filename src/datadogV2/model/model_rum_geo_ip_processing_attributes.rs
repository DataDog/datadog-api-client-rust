// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The GeoIP processing configuration of a RUM application.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RUMGeoIPProcessingAttributes {
    /// If `true`, the geolocation attributes derived from the client IP are dropped from collected events.
    #[serde(rename = "remove_geo")]
    pub remove_geo: bool,
    /// If `true`, the client IP is dropped from collected events.
    #[serde(rename = "remove_ip")]
    pub remove_ip: bool,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RUMGeoIPProcessingAttributes {
    pub fn new(remove_geo: bool, remove_ip: bool) -> RUMGeoIPProcessingAttributes {
        RUMGeoIPProcessingAttributes {
            remove_geo,
            remove_ip,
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

impl<'de> Deserialize<'de> for RUMGeoIPProcessingAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RUMGeoIPProcessingAttributesVisitor;
        impl<'a> Visitor<'a> for RUMGeoIPProcessingAttributesVisitor {
            type Value = RUMGeoIPProcessingAttributes;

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
                            remove_geo = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "remove_ip" => {
                            remove_ip = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let remove_geo = remove_geo.ok_or_else(|| M::Error::missing_field("remove_geo"))?;
                let remove_ip = remove_ip.ok_or_else(|| M::Error::missing_field("remove_ip"))?;

                let content = RUMGeoIPProcessingAttributes {
                    remove_geo,
                    remove_ip,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RUMGeoIPProcessingAttributesVisitor)
    }
}
