// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Attributes of a holdout record.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExperimentsHoldoutV2DTODataAttributes {
    /// End of the holdout analysis window.
    #[serde(rename = "analysis_end")]
    pub analysis_end: Option<chrono::DateTime<chrono::Utc>>,
    /// Start of the holdout analysis window.
    #[serde(rename = "analysis_start")]
    pub analysis_start: Option<chrono::DateTime<chrono::Utc>>,
    /// Writable metric groups and split properties returned when `include=configuration` is requested.
    #[serde(rename = "configuration")]
    pub configuration: Option<crate::datadogV2::model::ExperimentsHoldoutConfigurationV2>,
    /// End of the experiment inclusion window.
    #[serde(rename = "experiment_inclusion_end")]
    pub experiment_inclusion_end: Option<chrono::DateTime<chrono::Utc>>,
    /// Start of the experiment inclusion window.
    #[serde(rename = "experiment_inclusion_start")]
    pub experiment_inclusion_start: Option<chrono::DateTime<chrono::Utc>>,
    /// Exposure SQL model UUID for warehouse-backed holdouts. Null for Datadog-logged holdouts.
    #[serde(
        rename = "exposure_sql_model_id",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub exposure_sql_model_id: Option<Option<uuid::Uuid>>,
    /// How Datadog serves a MANAGED holdout. GLOBAL holdouts apply to every eligible experiment of a subject type. SELECTIVE holdouts apply only to the experiments attached to them. Null for EXTERNAL holdouts.
    #[serde(
        rename = "holdout_type",
        default,
        with = "::serde_with::rust::double_option"
    )]
    pub holdout_type: Option<
        Option<crate::datadogV2::model::ExperimentsExperimentHoldoutV2DTODataAttributesHoldoutType>,
    >,
    /// Unique key of the holdout.
    #[serde(rename = "key")]
    pub key: Option<String>,
    /// Display name of the holdout.
    #[serde(rename = "name")]
    pub name: Option<String>,
    /// Lifecycle phase of the holdout.
    #[serde(rename = "state")]
    pub state: Option<crate::datadogV2::model::ExperimentsHoldoutV2DTODataAttributesState>,
    /// Read-only after creation. Fraction of traffic in the status quo variant of an `EXTERNAL` holdout. Returned only when `include=configuration` is requested.
    #[serde(rename = "status_quo_weight")]
    pub status_quo_weight: Option<f64>,
    /// UUID of the holdout's subject type.
    #[serde(rename = "subject_type_id")]
    pub subject_type_id: Option<uuid::Uuid>,
    /// Fraction of eligible subjects enrolled in the holdout, from 0 to 1.
    #[serde(rename = "traffic_allocation")]
    pub traffic_allocation: Option<f64>,
    /// Whether Datadog serves this holdout through its feature flags. When false, your flagging system serves the holdout and Datadog analyzes its exposures.
    #[serde(rename = "uses_datadog_feature_flags")]
    pub uses_datadog_feature_flags: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ExperimentsHoldoutV2DTODataAttributes {
    pub fn new() -> ExperimentsHoldoutV2DTODataAttributes {
        ExperimentsHoldoutV2DTODataAttributes {
            analysis_end: None,
            analysis_start: None,
            configuration: None,
            experiment_inclusion_end: None,
            experiment_inclusion_start: None,
            exposure_sql_model_id: None,
            holdout_type: None,
            key: None,
            name: None,
            state: None,
            status_quo_weight: None,
            subject_type_id: None,
            traffic_allocation: None,
            uses_datadog_feature_flags: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn analysis_end(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.analysis_end = Some(value);
        self
    }

    pub fn analysis_start(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.analysis_start = Some(value);
        self
    }

    pub fn configuration(
        mut self,
        value: crate::datadogV2::model::ExperimentsHoldoutConfigurationV2,
    ) -> Self {
        self.configuration = Some(value);
        self
    }

    pub fn experiment_inclusion_end(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.experiment_inclusion_end = Some(value);
        self
    }

    pub fn experiment_inclusion_start(mut self, value: chrono::DateTime<chrono::Utc>) -> Self {
        self.experiment_inclusion_start = Some(value);
        self
    }

    pub fn exposure_sql_model_id(mut self, value: Option<uuid::Uuid>) -> Self {
        self.exposure_sql_model_id = Some(value);
        self
    }

    pub fn holdout_type(
        mut self,
        value: Option<
            crate::datadogV2::model::ExperimentsExperimentHoldoutV2DTODataAttributesHoldoutType,
        >,
    ) -> Self {
        self.holdout_type = Some(value);
        self
    }

    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }

    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }

    pub fn state(
        mut self,
        value: crate::datadogV2::model::ExperimentsHoldoutV2DTODataAttributesState,
    ) -> Self {
        self.state = Some(value);
        self
    }

    pub fn status_quo_weight(mut self, value: f64) -> Self {
        self.status_quo_weight = Some(value);
        self
    }

    pub fn subject_type_id(mut self, value: uuid::Uuid) -> Self {
        self.subject_type_id = Some(value);
        self
    }

    pub fn traffic_allocation(mut self, value: f64) -> Self {
        self.traffic_allocation = Some(value);
        self
    }

    pub fn uses_datadog_feature_flags(mut self, value: bool) -> Self {
        self.uses_datadog_feature_flags = Some(value);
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

impl Default for ExperimentsHoldoutV2DTODataAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ExperimentsHoldoutV2DTODataAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ExperimentsHoldoutV2DTODataAttributesVisitor;
        impl<'a> Visitor<'a> for ExperimentsHoldoutV2DTODataAttributesVisitor {
            type Value = ExperimentsHoldoutV2DTODataAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut analysis_end: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut analysis_start: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut configuration: Option<
                    crate::datadogV2::model::ExperimentsHoldoutConfigurationV2,
                > = None;
                let mut experiment_inclusion_end: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut experiment_inclusion_start: Option<chrono::DateTime<chrono::Utc>> = None;
                let mut exposure_sql_model_id: Option<Option<uuid::Uuid>> = None;
                let mut holdout_type: Option<Option<crate::datadogV2::model::ExperimentsExperimentHoldoutV2DTODataAttributesHoldoutType>> = None;
                let mut key: Option<String> = None;
                let mut name: Option<String> = None;
                let mut state: Option<
                    crate::datadogV2::model::ExperimentsHoldoutV2DTODataAttributesState,
                > = None;
                let mut status_quo_weight: Option<f64> = None;
                let mut subject_type_id: Option<uuid::Uuid> = None;
                let mut traffic_allocation: Option<f64> = None;
                let mut uses_datadog_feature_flags: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "analysis_end" => {
                            if v.is_null() {
                                continue;
                            }
                            analysis_end =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "analysis_start" => {
                            if v.is_null() {
                                continue;
                            }
                            analysis_start =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "configuration" => {
                            if v.is_null() {
                                continue;
                            }
                            configuration =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "experiment_inclusion_end" => {
                            if v.is_null() {
                                continue;
                            }
                            experiment_inclusion_end =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "experiment_inclusion_start" => {
                            if v.is_null() {
                                continue;
                            }
                            experiment_inclusion_start =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "exposure_sql_model_id" => {
                            exposure_sql_model_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "holdout_type" => {
                            holdout_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _holdout_type) = holdout_type {
                                match _holdout_type {
                                    Some(crate::datadogV2::model::ExperimentsExperimentHoldoutV2DTODataAttributesHoldoutType::UnparsedObject(_holdout_type)) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "key" => {
                            if v.is_null() {
                                continue;
                            }
                            key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "name" => {
                            if v.is_null() {
                                continue;
                            }
                            name = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "state" => {
                            if v.is_null() {
                                continue;
                            }
                            state = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _state) = state {
                                match _state {
                                    crate::datadogV2::model::ExperimentsHoldoutV2DTODataAttributesState::UnparsedObject(_state) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "status_quo_weight" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
                            status_quo_weight =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "subject_type_id" => {
                            if v.is_null() {
                                continue;
                            }
                            subject_type_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "traffic_allocation" => {
                            if v.is_null() || v.as_str() == Some("") {
                                continue;
                            }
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
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                let content = ExperimentsHoldoutV2DTODataAttributes {
                    analysis_end,
                    analysis_start,
                    configuration,
                    experiment_inclusion_end,
                    experiment_inclusion_start,
                    exposure_sql_model_id,
                    holdout_type,
                    key,
                    name,
                    state,
                    status_quo_weight,
                    subject_type_id,
                    traffic_allocation,
                    uses_datadog_feature_flags,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ExperimentsHoldoutV2DTODataAttributesVisitor)
    }
}
