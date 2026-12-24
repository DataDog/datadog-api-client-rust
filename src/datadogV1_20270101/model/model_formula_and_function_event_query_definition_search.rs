// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Search query configuration for events-platform queries.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FormulaAndFunctionEventQueryDefinitionSearch {
    /// Query.
    #[serde(rename = "query")]
    pub query: String,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FormulaAndFunctionEventQueryDefinitionSearch {
    pub fn new(query: String) -> FormulaAndFunctionEventQueryDefinitionSearch {
        FormulaAndFunctionEventQueryDefinitionSearch {
            query,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for FormulaAndFunctionEventQueryDefinitionSearch {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FormulaAndFunctionEventQueryDefinitionSearchVisitor;
        impl<'a> Visitor<'a> for FormulaAndFunctionEventQueryDefinitionSearchVisitor {
            type Value = FormulaAndFunctionEventQueryDefinitionSearch;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut query: Option<String> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "query" => {
                            query = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let query = query.ok_or_else(|| M::Error::missing_field("query"))?;

                let content = FormulaAndFunctionEventQueryDefinitionSearch { query, _unparsed };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FormulaAndFunctionEventQueryDefinitionSearchVisitor)
    }
}
