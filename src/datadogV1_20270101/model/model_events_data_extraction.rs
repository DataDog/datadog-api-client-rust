// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Data extraction rule for parsing fields from event attributes.
///
/// Supports two extraction modes:
/// - **Grok extraction** (`type: 'grokExtraction'`): Parsing rules follow Grok syntax, for example `%{date("yyyy-MM-dd"):date} user %{number:user_id} order %{word:status}`.
/// - **Regex extraction** (`type: 'regexExtraction'`): Regular expressions with named capture groups, for example `(?<user_id>\d+) order (?<status>\w+)`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventsDataExtraction {
    /// Column the expression will be run against. eg "message"
    #[serde(rename = "column")]
    pub column: String,
    /// Events Data Extraction Extraction.
    #[serde(rename = "extraction")]
    pub extraction: crate::datadogV1_20270101::model::EventsDataExtractionExtraction,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl EventsDataExtraction {
    pub fn new(
        column: String,
        extraction: crate::datadogV1_20270101::model::EventsDataExtractionExtraction,
    ) -> EventsDataExtraction {
        EventsDataExtraction {
            column,
            extraction,
            _unparsed: false,
        }
    }
}

impl<'de> Deserialize<'de> for EventsDataExtraction {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EventsDataExtractionVisitor;
        impl<'a> Visitor<'a> for EventsDataExtractionVisitor {
            type Value = EventsDataExtraction;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut column: Option<String> = None;
                let mut extraction: Option<
                    crate::datadogV1_20270101::model::EventsDataExtractionExtraction,
                > = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "column" => {
                            column = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "extraction" => {
                            extraction = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let column = column.ok_or_else(|| M::Error::missing_field("column"))?;
                let extraction = extraction.ok_or_else(|| M::Error::missing_field("extraction"))?;

                let content = EventsDataExtraction {
                    column,
                    extraction,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(EventsDataExtractionVisitor)
    }
}
