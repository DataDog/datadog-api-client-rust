// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Backend Retention Grid Request.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BackendRetentionGridRequest {
    /// Backend Retention Grid Query.
    #[serde(rename = "query")]
    pub query: crate::datadogV1_20270101::model::BackendRetentionGridQuery,
    /// Request type discriminator.
    #[serde(rename = "request_type")]
    pub request_type: crate::datadogV1_20270101::model::BackendRetentionGridRequestRequestType,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl BackendRetentionGridRequest {
    pub fn new(
        query: crate::datadogV1_20270101::model::BackendRetentionGridQuery,
        request_type: crate::datadogV1_20270101::model::BackendRetentionGridRequestRequestType,
    ) -> BackendRetentionGridRequest {
        BackendRetentionGridRequest {
            query,
            request_type,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for BackendRetentionGridRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct BackendRetentionGridRequestVisitor;
        impl<'a> Visitor<'a> for BackendRetentionGridRequestVisitor {
            type Value = BackendRetentionGridRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut query: Option<crate::datadogV1_20270101::model::BackendRetentionGridQuery> =
                    None;
                let mut request_type: Option<
                    crate::datadogV1_20270101::model::BackendRetentionGridRequestRequestType,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "request_type" => {
                            request_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _request_type) = request_type {
                                match _request_type {
                                    crate::datadogV1_20270101::model::BackendRetentionGridRequestRequestType::UnparsedObject(_request_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let request_type =
                    request_type.ok_or_else(|| M::Error::missing_field("request_type"))?;

                let content = BackendRetentionGridRequest {
                    query,
                    request_type,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(BackendRetentionGridRequestVisitor)
    }
}
