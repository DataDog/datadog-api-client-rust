// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Metadata shared by all recommendations in the response.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ClusterAutoscalingRecommendationsMeta {
    /// The time at which the recommendations were generated.
    #[serde(rename = "generated_at")]
    pub generated_at: chrono::DateTime<chrono::Utc>,
    /// An opaque UUID identifying the recommendation run.
    #[serde(rename = "recommendation_version")]
    pub recommendation_version: uuid::Uuid,
    /// If `true`, the latest run failed and the response contains the most recent successful recommendations.
    #[serde(rename = "stale")]
    pub stale: bool,
    /// Hourly cost totals across all returned node pools.
    #[serde(rename = "totals")]
    pub totals: crate::datadogV2::model::ClusterAutoscalingRecommendationTotals,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ClusterAutoscalingRecommendationsMeta {
    pub fn new(
        generated_at: chrono::DateTime<chrono::Utc>,
        recommendation_version: uuid::Uuid,
        stale: bool,
        totals: crate::datadogV2::model::ClusterAutoscalingRecommendationTotals,
    ) -> ClusterAutoscalingRecommendationsMeta {
        ClusterAutoscalingRecommendationsMeta {
            generated_at,
            recommendation_version,
            stale,
            totals,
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

impl<'de> Deserialize<'de> for ClusterAutoscalingRecommendationsMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ClusterAutoscalingRecommendationsMetaVisitor;
        impl<'a> Visitor<'a> for ClusterAutoscalingRecommendationsMetaVisitor {
            type Value = ClusterAutoscalingRecommendationsMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut generated_at: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut recommendation_version: Option<uuid::Uuid> = None;
                let mut stale: Option<bool> = None;
                let mut totals: Option<
                    crate::datadogV2::model::ClusterAutoscalingRecommendationTotals,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "generated_at" => {
                            generated_at =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "recommendation_version" => {
                            recommendation_version =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "stale" => {
                            stale = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "totals" => {
                            totals = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let generated_at =
                    generated_at.ok_or_else(|| M::Error::missing_field("generated_at"))?;
                let recommendation_version = recommendation_version
                    .ok_or_else(|| M::Error::missing_field("recommendation_version"))?;
                let stale = stale.ok_or_else(|| M::Error::missing_field("stale"))?;
                let totals = totals.ok_or_else(|| M::Error::missing_field("totals"))?;

                let content = ClusterAutoscalingRecommendationsMeta {
                    generated_at,
                    recommendation_version,
                    stale,
                    totals,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ClusterAutoscalingRecommendationsMetaVisitor)
    }
}
