// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// List stream widget request for Error Tracking issues.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IssueStreamRequest {
    /// Columns to display.
    #[serde(rename = "columns")]
    pub columns: Vec<crate::datadogV1_20270101::model::IssueStreamColumn>,
    /// List stream query for Error Tracking issues.
    #[serde(rename = "query")]
    pub query: crate::datadogV1_20270101::model::IssueStreamQuery,
    /// Event list response format discriminator.
    #[serde(rename = "response_format")]
    pub response_format: crate::datadogV1_20270101::model::ListStreamResponseFormat,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IssueStreamRequest {
    pub fn new(
        columns: Vec<crate::datadogV1_20270101::model::IssueStreamColumn>,
        query: crate::datadogV1_20270101::model::IssueStreamQuery,
        response_format: crate::datadogV1_20270101::model::ListStreamResponseFormat,
    ) -> IssueStreamRequest {
        IssueStreamRequest {
            columns,
            query,
            response_format,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for IssueStreamRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IssueStreamRequestVisitor;
        impl<'a> Visitor<'a> for IssueStreamRequestVisitor {
            type Value = IssueStreamRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut columns: Option<Vec<crate::datadogV1_20270101::model::IssueStreamColumn>> =
                    None;
                let mut query: Option<crate::datadogV1_20270101::model::IssueStreamQuery> = None;
                let mut response_format: Option<
                    crate::datadogV1_20270101::model::ListStreamResponseFormat,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "columns" => {
                            columns = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "response_format" => {
                            response_format =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _response_format) = response_format {
                                match _response_format {
                                    crate::datadogV1_20270101::model::ListStreamResponseFormat::UnparsedObject(_response_format) => {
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
                let columns = columns.ok_or_else(|| M::Error::missing_field("columns"))?;
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;
                let response_format =
                    response_format.ok_or_else(|| M::Error::missing_field("response_format"))?;

                let content = IssueStreamRequest {
                    columns,
                    query,
                    response_format,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IssueStreamRequestVisitor)
    }
}
