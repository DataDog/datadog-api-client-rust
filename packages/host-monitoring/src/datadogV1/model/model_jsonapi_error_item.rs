// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// API error response body.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JSONAPIErrorItem {
    /// An application-specific error code.
    #[serde(rename = "code")]
    pub code: Option<String>,
    /// A human-readable explanation specific to this occurrence of the error.
    #[serde(rename = "detail")]
    pub detail: Option<String>,
    /// Non-standard meta-information about the error.
    #[serde(rename = "meta")]
    pub meta: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// References to the source of the error.
    #[serde(rename = "source")]
    pub source: Option<crate::datadogV1::model::JSONAPIErrorItemSource>,
    /// Status code of the response.
    #[serde(rename = "status")]
    pub status: Option<String>,
    /// Short human-readable summary of the error.
    #[serde(rename = "title")]
    pub title: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl JSONAPIErrorItem {
    pub fn new() -> JSONAPIErrorItem {
        JSONAPIErrorItem {
            code: None,
            detail: None,
            meta: None,
            source: None,
            status: None,
            title: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }

    pub fn detail(mut self, value: String) -> Self {
        self.detail = Some(value);
        self
    }

    pub fn meta(mut self, value: std::collections::BTreeMap<String, serde_json::Value>) -> Self {
        self.meta = Some(value);
        self
    }

    pub fn source(mut self, value: crate::datadogV1::model::JSONAPIErrorItemSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }

    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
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

impl Default for JSONAPIErrorItem {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for JSONAPIErrorItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct JSONAPIErrorItemVisitor;
        impl<'a> Visitor<'a> for JSONAPIErrorItemVisitor {
            type Value = JSONAPIErrorItem;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut code: Option<String> = None;
                let mut detail: Option<String> = None;
                let mut meta: Option<std::collections::BTreeMap<String, serde_json::Value>> = None;
                let mut source: Option<crate::datadogV1::model::JSONAPIErrorItemSource> = None;
                let mut status: Option<String> = None;
                let mut title: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "code" => {
                            if v.is_null() {
                                continue;
                            }
                            code = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "detail" => {
                            if v.is_null() {
                                continue;
                            }
                            detail = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "meta" => {
                            if v.is_null() {
                                continue;
                            }
                            meta = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source" => {
                            if v.is_null() {
                                continue;
                            }
                            source = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            if v.is_null() {
                                continue;
                            }
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = JSONAPIErrorItem {
                    code,
                    detail,
                    meta,
                    source,
                    status,
                    title,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(JSONAPIErrorItemVisitor)
    }
}
