// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes for creating a holdout served by Datadog feature flags. `uses_datadog_feature_flags` defaults to `true` when omitted.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentsCreateManagedHoldoutV2RequestAttributes {
    /// End of the holdout analysis window (RFC 3339). Must be after `analysis_start`.
    #[serde(rename = "analysis_end")]
    pub analysis_end: chrono::DateTime<chrono::Utc>,
    /// Shared statistical analysis settings for both holdout phases.
    #[serde(rename = "analysis_plan")]
    pub analysis_plan: Option<crate::datadogV2::model::ExperimentsHoldoutAnalysisPlanV2Attributes>,
    /// Start of the holdout analysis window (RFC 3339). Must be at or after `experiment_inclusion_end`.
    #[serde(rename = "analysis_start")]
    pub analysis_start: chrono::DateTime<chrono::Utc>,
    /// Optional experiment UUIDs to seed on a `SELECTIVE` holdout. Not valid for `GLOBAL`.
    #[serde(rename = "covered_experiment_ids")]
    pub covered_experiment_ids: Option<Vec<uuid::Uuid>>,
    /// Primary and secondary decision metrics. Exactly one entry must have `is_primary` set to `true`.
    #[serde(rename = "decision_metrics")]
    pub decision_metrics: Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems>,
    /// End of the experiment inclusion window (RFC 3339). Must be after `experiment_inclusion_start`.
    #[serde(rename = "experiment_inclusion_end")]
    pub experiment_inclusion_end: chrono::DateTime<chrono::Utc>,
    /// Start of the experiment inclusion window (RFC 3339). Cannot be in the past for a `MANAGED` holdout.
    #[serde(rename = "experiment_inclusion_start")]
    pub experiment_inclusion_start: chrono::DateTime<chrono::Utc>,
    /// Optional exposure SQL model UUID for customer-logged `MANAGED` holdouts.
    #[serde(rename = "exposure_sql_model_id")]
    pub exposure_sql_model_id: Option<uuid::Uuid>,
    /// Coverage type for a `MANAGED` holdout.
    #[serde(rename = "holdout_type")]
    pub holdout_type: crate::datadogV2::model::ExperimentsHoldoutFilterType,
    /// Display name of the holdout.
    #[serde(rename = "name")]
    pub name: String,
    /// Datadog split-by properties. Omit or supply an empty list for warehouse-backed holdouts.
    #[serde(rename = "split_by_properties")]
    pub split_by_properties: Option<Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesSplitByPropertiesItems>>,
    /// UUID of the holdout's subject type.
    #[serde(rename = "subject_type_id")]
    pub subject_type_id: uuid::Uuid,
    /// Fraction of eligible subjects enrolled in the holdout, greater than 0 and at most 1.
    #[serde(rename = "traffic_allocation")]
    pub traffic_allocation: f64,
    /// Whether Datadog serves this holdout through its feature flags. Defaults to `true` when omitted.
    #[serde(rename = "uses_datadog_feature_flags")]
    pub uses_datadog_feature_flags: Option<bool>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool
}

impl ExperimentsCreateManagedHoldoutV2RequestAttributes {
    pub fn new(
        analysis_end: chrono::DateTime<chrono::Utc>,
        analysis_start: chrono::DateTime<chrono::Utc>,
        decision_metrics: Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems>,
        experiment_inclusion_end: chrono::DateTime<chrono::Utc>,
        experiment_inclusion_start: chrono::DateTime<chrono::Utc>,
        holdout_type: crate::datadogV2::model::ExperimentsHoldoutFilterType,
        name: String,
        subject_type_id: uuid::Uuid,
        traffic_allocation: f64,
    ) -> ExperimentsCreateManagedHoldoutV2RequestAttributes {
        ExperimentsCreateManagedHoldoutV2RequestAttributes {
            analysis_end,
            analysis_plan: None,
            analysis_start,
            covered_experiment_ids: None,
            decision_metrics,
            experiment_inclusion_end,
            experiment_inclusion_start,
            exposure_sql_model_id: None,
            holdout_type,
            name,
            split_by_properties: None,
            subject_type_id,
            traffic_allocation,
            uses_datadog_feature_flags: None,
            _unparsed: false,
        }
    }

    pub fn analysis_plan(
        mut self,
        value: crate::datadogV2::model::ExperimentsHoldoutAnalysisPlanV2Attributes,
    ) -> Self {
        self.analysis_plan = Some(value);
        self
    }

    pub fn covered_experiment_ids(mut self, value: Vec<uuid::Uuid>) -> Self {
        self.covered_experiment_ids = Some(value);
        self
    }

    pub fn exposure_sql_model_id(mut self, value: uuid::Uuid) -> Self {
        self.exposure_sql_model_id = Some(value);
        self
    }

    pub fn split_by_properties(
        mut self,
        value: Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesSplitByPropertiesItems>,
    ) -> Self {
        self.split_by_properties = Some(value);
        self
    }

    pub fn uses_datadog_feature_flags(mut self, value: bool) -> Self {
        self.uses_datadog_feature_flags = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for ExperimentsCreateManagedHoldoutV2RequestAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ExperimentsCreateManagedHoldoutV2RequestAttributesVisitor;
        impl<'a> Visitor<'a> for ExperimentsCreateManagedHoldoutV2RequestAttributesVisitor {
            type Value = ExperimentsCreateManagedHoldoutV2RequestAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut analysis_end: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut analysis_plan: Option<
                    crate::datadogV2::model::ExperimentsHoldoutAnalysisPlanV2Attributes,
                > = None;
                let mut analysis_start: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut covered_experiment_ids: Option<Vec<uuid::Uuid>> = None;
                let mut decision_metrics: Option<Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesDecisionMetricsItems>> = None;
                let mut experiment_inclusion_end: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut experiment_inclusion_start: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut exposure_sql_model_id: Option<uuid::Uuid> = None;
                let mut holdout_type: Option<
                    crate::datadogV2::model::ExperimentsHoldoutFilterType,
                > = None;
                let mut name: Option<String> = None;
                let mut split_by_properties: Option<Vec<crate::datadogV2::model::ExperimentsCreateExperimentV2RequestDataAttributesSplitByPropertiesItems>> = None;
                let mut subject_type_id: Option<uuid::Uuid> = None;
                let mut traffic_allocation: Option<f64> = None;
                let mut uses_datadog_feature_flags: Option<bool> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "analysis_end" => {
                            analysis_end =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "analysis_plan" => {
                            if v.is_null() {
                                continue;
                            }
                            analysis_plan =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "analysis_start" => {
                            analysis_start =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "covered_experiment_ids" => {
                            if v.is_null() {
                                continue;
                            }
                            covered_experiment_ids =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "decision_metrics" => {
                            decision_metrics =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "experiment_inclusion_end" => {
                            experiment_inclusion_end =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "experiment_inclusion_start" => {
                            experiment_inclusion_start =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "exposure_sql_model_id" => {
                            if v.is_null() {
                                continue;
                            }
                            exposure_sql_model_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "holdout_type" => {
                            holdout_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _holdout_type) = holdout_type {
                                match _holdout_type {
                                    crate::datadogV2::model::ExperimentsHoldoutFilterType::UnparsedObject(_holdout_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "name" => {
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "split_by_properties" => {
                            if v.is_null() {
                                continue;
                            }
                            split_by_properties =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "subject_type_id" => {
                            subject_type_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "traffic_allocation" => {
                            traffic_allocation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "uses_datadog_feature_flags" => {
                            if v.is_null() {
                                continue;
                            }
                            uses_datadog_feature_flags =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let analysis_end =
                    analysis_end.ok_or_else(|| M::Error::missing_field("analysis_end"))?;
                let analysis_start =
                    analysis_start.ok_or_else(|| M::Error::missing_field("analysis_start"))?;
                let decision_metrics =
                    decision_metrics.ok_or_else(|| M::Error::missing_field("decision_metrics"))?;
                let experiment_inclusion_end = experiment_inclusion_end
                    .ok_or_else(|| M::Error::missing_field("experiment_inclusion_end"))?;
                let experiment_inclusion_start = experiment_inclusion_start
                    .ok_or_else(|| M::Error::missing_field("experiment_inclusion_start"))?;
                let holdout_type =
                    holdout_type.ok_or_else(|| M::Error::missing_field("holdout_type"))?;
                let name = name.ok_or_else(|| M::Error::missing_field("name"))?;
                let subject_type_id =
                    subject_type_id.ok_or_else(|| M::Error::missing_field("subject_type_id"))?;
                let traffic_allocation = traffic_allocation
                    .ok_or_else(|| M::Error::missing_field("traffic_allocation"))?;

                let content = ExperimentsCreateManagedHoldoutV2RequestAttributes {
                    analysis_end,
                    analysis_plan,
                    analysis_start,
                    covered_experiment_ids,
                    decision_metrics,
                    experiment_inclusion_end,
                    experiment_inclusion_start,
                    exposure_sql_model_id,
                    holdout_type,
                    name,
                    split_by_properties,
                    subject_type_id,
                    traffic_allocation,
                    uses_datadog_feature_flags,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ExperimentsCreateManagedHoldoutV2RequestAttributesVisitor)
    }
}
