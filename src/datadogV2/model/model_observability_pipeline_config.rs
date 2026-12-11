// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Specifies the pipeline's configuration, including its sources, processors, and destinations.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineConfig {
    /// Anomaly detection settings for the pipeline.
    /// Only applies to `logs` pipelines. Requires Observability Pipelines Worker 2.25 or later.
    #[serde(rename = "anomaly_detection")]
    pub anomaly_detection: Option<crate::datadogV2::model::ObservabilityPipelineAnomalyDetection>,
    /// A list of destination components where processed logs are sent.
    #[serde(rename = "destinations")]
    pub destinations: Vec<crate::datadogV2::model::ObservabilityPipelineConfigDestinationItem>,
    /// Set to `true` to enable end-to-end acknowledgments for the pipeline.
    /// Requires Observability Pipelines Worker 2.14 or later.
    #[serde(rename = "end_to_end_acknowledgements")]
    pub end_to_end_acknowledgements: Option<bool>,
    /// The type of data being ingested. Defaults to `logs` if not specified.
    #[serde(rename = "pipeline_type")]
    pub pipeline_type: Option<crate::datadogV2::model::ObservabilityPipelineConfigPipelineType>,
    /// A list of processor groups that transform or enrich log data.
    #[serde(rename = "processor_groups")]
    pub processor_groups:
        Option<Vec<crate::datadogV2::model::ObservabilityPipelineConfigProcessorGroup>>,
    /// A list of processor groups that transform or enrich log data.
    ///
    /// **Deprecated:** This field is deprecated, you should now use the processor_groups field.
    #[deprecated]
    #[serde(rename = "processors")]
    pub processors: Option<Vec<crate::datadogV2::model::ObservabilityPipelineConfigProcessorGroup>>,
    /// A list of configured data sources for the pipeline.
    #[serde(rename = "sources")]
    pub sources: Vec<crate::datadogV2::model::ObservabilityPipelineConfigSourceItem>,
    /// Optional base64-encoded metadata used for UI rendering. Treat this value as opaque and do not edit it manually.
    /// Preserve the exact value returned by the API when updating a pipeline. Omit it to remove the UI rendering hints.
    /// The decoded JSON object must not exceed 10,240 bytes. Invalid metadata is discarded without rejecting an otherwise valid pipeline.
    #[serde(rename = "ui_metadata")]
    pub ui_metadata: Option<String>,
    /// Set to `true` to continue using the legacy search syntax while migrating filter queries. After migrating all queries to the new syntax, set to `false`.
    /// The legacy syntax is deprecated and will eventually be removed.
    /// Requires Observability Pipelines Worker 2.11 or later.
    /// Only applies to `logs` pipelines. This field is ignored for `metrics` and `traces` pipelines.
    /// See [Upgrade Your Filter Queries to the New Search Syntax](<https://docs.datadoghq.com/observability_pipelines/guide/upgrade_your_filter_queries_to_the_new_search_syntax/>) for more information.
    #[serde(rename = "use_legacy_search_syntax")]
    pub use_legacy_search_syntax: Option<bool>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineConfig {
    pub fn new(
        destinations: Vec<crate::datadogV2::model::ObservabilityPipelineConfigDestinationItem>,
        sources: Vec<crate::datadogV2::model::ObservabilityPipelineConfigSourceItem>,
    ) -> ObservabilityPipelineConfig {
        #[allow(deprecated)]
        ObservabilityPipelineConfig {
            anomaly_detection: None,
            destinations,
            end_to_end_acknowledgements: None,
            pipeline_type: None,
            processor_groups: None,
            processors: None,
            sources,
            ui_metadata: None,
            use_legacy_search_syntax: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn anomaly_detection(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineAnomalyDetection,
    ) -> Self {
        self.anomaly_detection = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn end_to_end_acknowledgements(mut self, value: bool) -> Self {
        self.end_to_end_acknowledgements = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn pipeline_type(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineConfigPipelineType,
    ) -> Self {
        self.pipeline_type = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn processor_groups(
        mut self,
        value: Vec<crate::datadogV2::model::ObservabilityPipelineConfigProcessorGroup>,
    ) -> Self {
        self.processor_groups = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn processors(
        mut self,
        value: Vec<crate::datadogV2::model::ObservabilityPipelineConfigProcessorGroup>,
    ) -> Self {
        self.processors = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn ui_metadata(mut self, value: String) -> Self {
        self.ui_metadata = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn use_legacy_search_syntax(mut self, value: bool) -> Self {
        self.use_legacy_search_syntax = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineConfig {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineConfigVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineConfigVisitor {
            type Value = ObservabilityPipelineConfig;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut anomaly_detection: Option<
                    crate::datadogV2::model::ObservabilityPipelineAnomalyDetection,
                > = None;
                let mut destinations: Option<
                    Vec<crate::datadogV2::model::ObservabilityPipelineConfigDestinationItem>,
                > = None;
                let mut end_to_end_acknowledgements: Option<bool> = None;
                let mut pipeline_type: Option<
                    crate::datadogV2::model::ObservabilityPipelineConfigPipelineType,
                > = None;
                let mut processor_groups: Option<
                    Vec<crate::datadogV2::model::ObservabilityPipelineConfigProcessorGroup>,
                > = None;
                let mut processors: Option<
                    Vec<crate::datadogV2::model::ObservabilityPipelineConfigProcessorGroup>,
                > = None;
                let mut sources: Option<
                    Vec<crate::datadogV2::model::ObservabilityPipelineConfigSourceItem>,
                > = None;
                let mut ui_metadata: Option<String> = None;
                let mut use_legacy_search_syntax: Option<bool> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "anomaly_detection" => {
                            if v.is_null() {
                                continue;
                            }
                            anomaly_detection =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "destinations" => {
                            destinations =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "end_to_end_acknowledgements" => {
                            if v.is_null() {
                                continue;
                            }
                            end_to_end_acknowledgements =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "pipeline_type" => {
                            if v.is_null() {
                                continue;
                            }
                            pipeline_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _pipeline_type) = pipeline_type {
                                match _pipeline_type {
                                    crate::datadogV2::model::ObservabilityPipelineConfigPipelineType::UnparsedObject(_pipeline_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "processor_groups" => {
                            if v.is_null() {
                                continue;
                            }
                            processor_groups =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "processors" => {
                            if v.is_null() {
                                continue;
                            }
                            processors = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sources" => {
                            sources = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "ui_metadata" => {
                            if v.is_null() {
                                continue;
                            }
                            ui_metadata =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "use_legacy_search_syntax" => {
                            if v.is_null() {
                                continue;
                            }
                            use_legacy_search_syntax =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let destinations =
                    destinations.ok_or_else(|| M::Error::missing_field("destinations"))?;
                let sources = sources.ok_or_else(|| M::Error::missing_field("sources"))?;

                #[allow(deprecated)]
                let content = ObservabilityPipelineConfig {
                    anomaly_detection,
                    destinations,
                    end_to_end_acknowledgements,
                    pipeline_type,
                    processor_groups,
                    processors,
                    sources,
                    ui_metadata,
                    use_legacy_search_syntax,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineConfigVisitor)
    }
}
