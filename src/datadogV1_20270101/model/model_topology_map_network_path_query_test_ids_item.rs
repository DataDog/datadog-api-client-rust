// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Topology Map Network Path Query Test Ids Item.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TopologyMapNetworkPathQueryTestIdsItem {
    /// Topology Map Network Path Query Test Ids Item Id Type.
    #[serde(rename = "id_type")]
    pub id_type: crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryTestIdsItemIdType,
    /// Value.
    #[serde(rename = "value")]
    pub value: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TopologyMapNetworkPathQueryTestIdsItem {
    pub fn new(
        id_type: crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryTestIdsItemIdType,
        value: String,
    ) -> TopologyMapNetworkPathQueryTestIdsItem {
        TopologyMapNetworkPathQueryTestIdsItem {
            id_type,
            value,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for TopologyMapNetworkPathQueryTestIdsItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TopologyMapNetworkPathQueryTestIdsItemVisitor;
        impl<'a> Visitor<'a> for TopologyMapNetworkPathQueryTestIdsItemVisitor {
            type Value = TopologyMapNetworkPathQueryTestIdsItem;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut id_type: Option<
                    crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryTestIdsItemIdType,
                > = None;
                let mut value: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "id_type" => {
                            id_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _id_type) = id_type {
                                match _id_type {
                                    crate::datadogV1_20270101::model::TopologyMapNetworkPathQueryTestIdsItemIdType::UnparsedObject(_id_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "value" => {
                            value = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let id_type = id_type.ok_or_else(|| M::Error::missing_field("id_type"))?;
                let value = value.ok_or_else(|| M::Error::missing_field("value"))?;

                let content = TopologyMapNetworkPathQueryTestIdsItem {
                    id_type,
                    value,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TopologyMapNetworkPathQueryTestIdsItemVisitor)
    }
}
