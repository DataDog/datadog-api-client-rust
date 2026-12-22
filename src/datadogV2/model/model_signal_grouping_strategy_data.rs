// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// A signal grouping strategy resource.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SignalGroupingStrategyData {
    /// The attributes of an effective signal grouping strategy.
    #[serde(rename = "attributes")]
    pub attributes: crate::datadogV2::model::SignalGroupingStrategyAttributes,
    /// The strategy identifier.
    #[serde(rename = "id")]
    pub id: String,
    /// Links related to a strategy.
    #[serde(rename = "links")]
    pub links: Option<crate::datadogV2::model::SignalGroupingStrategyLinks>,
    /// The signal grouping strategy resource type.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::SignalGroupingStrategiesType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SignalGroupingStrategyData {
    pub fn new(
        attributes: crate::datadogV2::model::SignalGroupingStrategyAttributes,
        id: String,
        type_: crate::datadogV2::model::SignalGroupingStrategiesType,
    ) -> SignalGroupingStrategyData {
        SignalGroupingStrategyData {
            attributes,
            id,
            links: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn links(mut self, value: crate::datadogV2::model::SignalGroupingStrategyLinks) -> Self {
        self.links = Some(value);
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

impl<'de> Deserialize<'de> for SignalGroupingStrategyData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SignalGroupingStrategyDataVisitor;
        impl<'a> Visitor<'a> for SignalGroupingStrategyDataVisitor {
            type Value = SignalGroupingStrategyData;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attributes: Option<
                    crate::datadogV2::model::SignalGroupingStrategyAttributes,
                > = None;
                let mut id: Option<String> = None;
                let mut links: Option<crate::datadogV2::model::SignalGroupingStrategyLinks> = None;
                let mut type_: Option<crate::datadogV2::model::SignalGroupingStrategiesType> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "attributes" => {
                            attributes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "links" => {
                            if v.is_null() {
                                continue;
                            }
                            links = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::SignalGroupingStrategiesType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let attributes = attributes.ok_or_else(|| M::Error::missing_field("attributes"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = SignalGroupingStrategyData {
                    attributes,
                    id,
                    links,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SignalGroupingStrategyDataVisitor)
    }
}
