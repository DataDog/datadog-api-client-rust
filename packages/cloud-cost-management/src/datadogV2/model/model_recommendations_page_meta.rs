// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Top-level JSON:API meta object for paginated cost recommendation responses.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsPageMeta {
    /// Pagination metadata for a page of cost recommendations.
    #[serde(rename = "page")]
    pub page: Option<crate::datadogV2::model::RecommendationsPageMetaPage>,
    /// The status view applied to the recommendations.
    #[serde(rename = "view")]
    pub view: Option<String>,
    /// The time range read: the request's `from` and `to` resolved to the millisecond (a fractional
    /// time rounds up), or their defaults. The range includes the events with `from` <= timestamp < `to`.
    #[serde(rename = "window")]
    pub window: Option<crate::datadogV2::model::CostRecommendationWindow>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsPageMeta {
    pub fn new() -> RecommendationsPageMeta {
        RecommendationsPageMeta {
            page: None,
            view: None,
            window: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn page(mut self, value: crate::datadogV2::model::RecommendationsPageMetaPage) -> Self {
        self.page = Some(value);
        self
    }

    pub fn view(mut self, value: String) -> Self {
        self.view = Some(value);
        self
    }

    pub fn window(mut self, value: crate::datadogV2::model::CostRecommendationWindow) -> Self {
        self.window = Some(value);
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

impl Default for RecommendationsPageMeta {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for RecommendationsPageMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsPageMetaVisitor;
        impl<'a> Visitor<'a> for RecommendationsPageMetaVisitor {
            type Value = RecommendationsPageMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut page: Option<crate::datadogV2::model::RecommendationsPageMetaPage> = None;
                let mut view: Option<String> = None;
                let mut window: Option<crate::datadogV2::model::CostRecommendationWindow> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "page" => {
                            if v.is_null() {
                                continue;
                            }
                            page = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "view" => {
                            if v.is_null() {
                                continue;
                            }
                            view = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "window" => {
                            if v.is_null() {
                                continue;
                            }
                            window = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = RecommendationsPageMeta {
                    page,
                    view,
                    window,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RecommendationsPageMetaVisitor)
    }
}
