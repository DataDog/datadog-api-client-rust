// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes describing a single cost recommendation.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CostRecommendationDataAttributes {
    /// Cloud provider of the resource, the same value as the `@cloud_provider` attribute.
    #[serde(rename = "cloud_provider")]
    pub cloud_provider: Option<String>,
    /// The parts of the recommendation's attributes selected by the request's `@` `projection` paths,
    /// with the event's structure and JSON types: `custom.a.b` holds the attribute `@a.b`. Present only
    /// when the request has `projection` and a path matched.
    #[serde(rename = "custom")]
    pub custom: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Current daily cost of the resource, the same amount as the `@daily_cost` attribute. Multiply by 30
    /// for a monthly amount or by 365 for a yearly amount.
    #[serde(rename = "daily_cost")]
    pub daily_cost: Option<crate::datadogV2::model::CostRecommendationDataAttributesDailyCost>,
    /// Datadog resource key identifying the recommended resource.
    #[serde(rename = "dd_resource_key")]
    pub dd_resource_key: Option<String>,
    /// Effort to apply the recommendation (`low`, `medium`, or `high`), the same value as the `@effort`
    /// attribute. Sort by `@effort_ordinal` to order by effort.
    #[serde(rename = "effort")]
    pub effort: Option<String>,
    /// Selected recommendation fields. Omitted when no requested fields match.
    /// Deprecated: use `projection` and the `custom` attribute instead.
    #[deprecated]
    #[serde(rename = "extra_fields")]
    pub extra_fields: Option<Vec<crate::datadogV2::model::CostRecommendationExtraField>>,
    /// Estimated daily savings if the recommendation is applied, the same amount as the
    /// `@potential_daily_savings` attribute. Multiply by 30 for a monthly amount or by 365 for a yearly
    /// amount. For the amount in the currency of the cloud bill, add
    /// `@potential_daily_savings_details.bill.*` to the search `projection`.
    #[serde(rename = "potential_daily_savings")]
    pub potential_daily_savings:
        Option<crate::datadogV2::model::CostRecommendationDataAttributesPotentialDailySavings>,
    /// The kind of recommendation (for example, `terminate` or `rightsize`).
    #[serde(rename = "recommendation_type")]
    pub recommendation_type: Option<String>,
    /// ID of the recommender that produced the recommendation (for example,
    /// `aws_ec2_instance_downsize`).
    #[serde(rename = "recommender_id")]
    pub recommender_id: Option<String>,
    /// Cloud provider identifier of the resource.
    #[serde(rename = "resource_id")]
    pub resource_id: Option<String>,
    /// Resource type (for example, `aws_ec2_instance`).
    #[serde(rename = "resource_type")]
    pub resource_type: Option<String>,
    /// Risk of applying the recommendation (`low`, `medium`, or `high`), the same value as the `@risk`
    /// attribute. Sort by `@risk_ordinal` to order by risk.
    #[serde(rename = "risk")]
    pub risk: Option<String>,
    /// Status of the recommendation (for example, `Open`, `In Progress`, `Completed`, or `Dismissed`).
    /// When the time range holds only the latest generation, this is the live status, including
    /// dismissals and work item changes made in the last few minutes; the `@status` attribute can lag
    /// behind it by up to about 3 minutes. Otherwise, for any range that includes an older generation
    /// (even one alone), it is the status stored with the row, the same value as `@status`.
    #[serde(rename = "status")]
    pub status: Option<String>,
    /// The tags selected by the request's bare `projection` paths, by tag key: `tag.env` holds the values
    /// of the tag `env`. Present only when the request has `projection` and a tag matched.
    #[serde(rename = "tag")]
    pub tag: Option<std::collections::BTreeMap<String, Vec<String>>>,
    /// Tags attached to the recommended resource.
    #[serde(rename = "tags")]
    pub tags: Option<Vec<String>>,
    /// Time of the generation this row comes from. Recommendations are generated once a day, so a
    /// request over several days returns one row per recommendation per generation.
    #[serde(rename = "timestamp")]
    pub timestamp: Option<chrono::DateTime<chrono::Utc>>,
    /// The Cloud Cost Management work item tracking the recommendation. Omitted when the recommendation
    /// has no work item. Use its `key` with the Case Management API to read or update the work item.
    #[serde(rename = "work_item")]
    pub work_item: Option<crate::datadogV2::model::CostRecommendationWorkItem>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CostRecommendationDataAttributes {
    pub fn new() -> CostRecommendationDataAttributes {
        #[allow(deprecated)]
        CostRecommendationDataAttributes {
            cloud_provider: None,
            custom: None,
            daily_cost: None,
            dd_resource_key: None,
            effort: None,
            extra_fields: None,
            potential_daily_savings: None,
            recommendation_type: None,
            recommender_id: None,
            resource_id: None,
            resource_type: None,
            risk: None,
            status: None,
            tag: None,
            tags: None,
            timestamp: None,
            work_item: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn cloud_provider(mut self, value: String) -> Self {
        self.cloud_provider = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn custom(mut self, value: std::collections::BTreeMap<String, serde_json::Value>) -> Self {
        self.custom = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn daily_cost(
        mut self,
        value: crate::datadogV2::model::CostRecommendationDataAttributesDailyCost,
    ) -> Self {
        self.daily_cost = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn dd_resource_key(mut self, value: String) -> Self {
        self.dd_resource_key = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn effort(mut self, value: String) -> Self {
        self.effort = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn extra_fields(
        mut self,
        value: Vec<crate::datadogV2::model::CostRecommendationExtraField>,
    ) -> Self {
        self.extra_fields = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn potential_daily_savings(
        mut self,
        value: crate::datadogV2::model::CostRecommendationDataAttributesPotentialDailySavings,
    ) -> Self {
        self.potential_daily_savings = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn recommendation_type(mut self, value: String) -> Self {
        self.recommendation_type = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn recommender_id(mut self, value: String) -> Self {
        self.recommender_id = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn resource_id(mut self, value: String) -> Self {
        self.resource_id = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn resource_type(mut self, value: String) -> Self {
        self.resource_type = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn risk(mut self, value: String) -> Self {
        self.risk = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn tag(mut self, value: std::collections::BTreeMap<String, Vec<String>>) -> Self {
        self.tag = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn timestamp(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.timestamp = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn work_item(mut self, value: crate::datadogV2::model::CostRecommendationWorkItem) -> Self {
        self.work_item = Some(value);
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

impl Default for CostRecommendationDataAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for CostRecommendationDataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CostRecommendationDataAttributesVisitor;
        impl<'a> Visitor<'a> for CostRecommendationDataAttributesVisitor {
            type Value = CostRecommendationDataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cloud_provider: Option<String> = None;
                let mut custom: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut daily_cost: Option<
                    crate::datadogV2::model::CostRecommendationDataAttributesDailyCost,
                > = None;
                let mut dd_resource_key: Option<String> = None;
                let mut effort: Option<String> = None;
                let mut extra_fields: Option<
                    Vec<crate::datadogV2::model::CostRecommendationExtraField>,
                > = None;
                let mut potential_daily_savings: Option<
                    crate::datadogV2::model::CostRecommendationDataAttributesPotentialDailySavings,
                > = None;
                let mut recommendation_type: Option<String> = None;
                let mut recommender_id: Option<String> = None;
                let mut resource_id: Option<String> = None;
                let mut resource_type: Option<String> = None;
                let mut risk: Option<String> = None;
                let mut status: Option<String> = None;
                let mut tag: Option<std::collections::BTreeMap<String, Vec<String>>> = None;
                let mut tags: Option<Vec<String>> = None;
                let mut timestamp: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut work_item: Option<crate::datadogV2::model::CostRecommendationWorkItem> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cloud_provider" => {
                            if v.is_null() {
                                continue;
                            }
                            cloud_provider =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "custom" => {
                            if v.is_null() {
                                continue;
                            }
                            custom = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "daily_cost" => {
                            if v.is_null() {
                                continue;
                            }
                            daily_cost = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "dd_resource_key" => {
                            if v.is_null() {
                                continue;
                            }
                            dd_resource_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "effort" => {
                            if v.is_null() {
                                continue;
                            }
                            effort = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "extra_fields" => {
                            if v.is_null() {
                                continue;
                            }
                            extra_fields =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "potential_daily_savings" => {
                            if v.is_null() {
                                continue;
                            }
                            potential_daily_savings =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "recommendation_type" => {
                            if v.is_null() {
                                continue;
                            }
                            recommendation_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "recommender_id" => {
                            if v.is_null() {
                                continue;
                            }
                            recommender_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_id" => {
                            if v.is_null() {
                                continue;
                            }
                            resource_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "resource_type" => {
                            if v.is_null() {
                                continue;
                            }
                            resource_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "risk" => {
                            if v.is_null() {
                                continue;
                            }
                            risk = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            if v.is_null() {
                                continue;
                            }
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tag" => {
                            if v.is_null() {
                                continue;
                            }
                            tag = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tags" => {
                            if v.is_null() {
                                continue;
                            }
                            tags = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "timestamp" => {
                            if v.is_null() {
                                continue;
                            }
                            timestamp = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "work_item" => {
                            if v.is_null() {
                                continue;
                            }
                            work_item = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                #[allow(deprecated)]
                let content = CostRecommendationDataAttributes {
                    cloud_provider,
                    custom,
                    daily_cost,
                    dd_resource_key,
                    effort,
                    extra_fields,
                    potential_daily_savings,
                    recommendation_type,
                    recommender_id,
                    resource_id,
                    resource_type,
                    risk,
                    status,
                    tag,
                    tags,
                    timestamp,
                    work_item,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CostRecommendationDataAttributesVisitor)
    }
}
