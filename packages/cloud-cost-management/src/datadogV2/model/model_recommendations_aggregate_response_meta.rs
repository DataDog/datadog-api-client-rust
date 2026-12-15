// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Metadata about the aggregation.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RecommendationsAggregateResponseMeta {
    /// True when some buckets were dropped while aggregating, so values and the choice of top buckets
    /// may be approximate.
    #[serde(rename = "approximate")]
    pub approximate: bool,
    /// Outputs of computes that have no value in any bucket.
    #[serde(rename = "missing_computes")]
    pub missing_computes: Vec<String>,
    /// Number of recommendations matching the filter whose status changed in the last few minutes, for
    /// example through a dismissal or a work item update. The buckets use the recorded status, which can
    /// lag by up to about 3 minutes, so up to this many recommendations may be counted under their
    /// previous status. `0` means the buckets agree with the live status. Always `0` when the time range
    /// doesn't include the latest generation. When `filter` mentions status, dismissal, or work item
    /// attributes (text containing `status`, `dismiss`, or `work_item`, such as `@status` or
    /// `@is_dismissed`), the filter isn't applied to this count, which then covers every recently changed recommendation in the latest
    /// generation of the time range, so it is an upper bound.
    #[serde(rename = "recently_changed")]
    pub recently_changed: i64,
    /// The status view applied to the recommendations.
    #[serde(rename = "view")]
    pub view: String,
    /// The time range read: the request's `from` and `to` resolved to the millisecond (a fractional
    /// time rounds up), or their defaults. The range includes the events with `from` <= timestamp < `to`.
    #[serde(rename = "window")]
    pub window: crate::datadogV2::model::CostRecommendationWindow,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl RecommendationsAggregateResponseMeta {
    pub fn new(
        approximate: bool,
        missing_computes: Vec<String>,
        recently_changed: i64,
        view: String,
        window: crate::datadogV2::model::CostRecommendationWindow,
    ) -> RecommendationsAggregateResponseMeta {
        RecommendationsAggregateResponseMeta {
            approximate,
            missing_computes,
            recently_changed,
            view,
            window,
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

impl<'de> Deserialize<'de> for RecommendationsAggregateResponseMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RecommendationsAggregateResponseMetaVisitor;
        impl<'a> Visitor<'a> for RecommendationsAggregateResponseMetaVisitor {
            type Value = RecommendationsAggregateResponseMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut approximate: Option<bool> = None;
                let mut missing_computes: Option<Vec<String>> = None;
                let mut recently_changed: Option<i64> = None;
                let mut view: Option<String> = None;
                let mut window: Option<crate::datadogV2::model::CostRecommendationWindow> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "approximate" => {
                            approximate =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "missing_computes" => {
                            missing_computes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "recently_changed" => {
                            recently_changed =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "view" => {
                            view = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "window" => {
                            window = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let approximate =
                    approximate.ok_or_else(|| M::Error::missing_field("approximate"))?;
                let missing_computes =
                    missing_computes.ok_or_else(|| M::Error::missing_field("missing_computes"))?;
                let recently_changed =
                    recently_changed.ok_or_else(|| M::Error::missing_field("recently_changed"))?;
                let view = view.ok_or_else(|| M::Error::missing_field("view"))?;
                let window = window.ok_or_else(|| M::Error::missing_field("window"))?;

                let content = RecommendationsAggregateResponseMeta {
                    approximate,
                    missing_computes,
                    recently_changed,
                    view,
                    window,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(RecommendationsAggregateResponseMetaVisitor)
    }
}
