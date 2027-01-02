// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Request definition for infrastructure-backed host map widgets supporting entity filtering, hierarchical grouping, and scalar metrics.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HostmapInfrastructureRequest {
    /// Request definition for infrastructure-backed host map widgets supporting entity filtering, hierarchical grouping, and scalar metrics.
    #[serde(rename = "child")]
    pub child: Option<crate::datadogV1_20270101::model::HostmapInfrastructureRequest>,
    /// Conditional formatting rules.
    #[serde(rename = "conditional_formats")]
    pub conditional_formats: Option<Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>>,
    /// Additional requests on related datasources that are joined to the entity.
    /// These provide additional data used to define dimensions of the map, like the color.
    #[serde(rename = "enrichments")]
    pub enrichments: Vec<crate::datadogV1_20270101::model::HostmapScalarFormulaRequest>,
    /// Filter string to apply to infrastructure entities (for example, `env:prod` or `cloud_provider:aws`).
    #[serde(rename = "filter")]
    pub filter: Option<String>,
    /// Determines how nodes are organized in the map.
    /// The hierarchy of grouping is implied by the ordering in the array.
    #[serde(rename = "group_by")]
    pub group_by: Option<Vec<crate::datadogV1_20270101::model::HostmapGroupBy>>,
    /// Whether to show nodes without group assignments.
    #[serde(rename = "no_group_hosts")]
    pub no_group_hosts: Option<bool>,
    /// Whether to show nodes without metric values.
    #[serde(rename = "no_metric_hosts")]
    pub no_metric_hosts: Option<bool>,
    /// Hostmap Node Type.
    #[serde(rename = "node_type")]
    pub node_type: crate::datadogV1_20270101::model::HostmapNodeType,
    /// Request type discriminator.
    #[serde(rename = "request_type")]
    pub request_type: crate::datadogV1_20270101::model::HostmapInfrastructureRequestRequestType,
    /// Deprecated - Style applied to the legacy metric-based host map widget.
    #[serde(rename = "style")]
    pub style: Option<crate::datadogV1_20270101::model::HostmapStyle>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl HostmapInfrastructureRequest {
    pub fn new(
        enrichments: Vec<crate::datadogV1_20270101::model::HostmapScalarFormulaRequest>,
        node_type: crate::datadogV1_20270101::model::HostmapNodeType,
        request_type: crate::datadogV1_20270101::model::HostmapInfrastructureRequestRequestType,
    ) -> HostmapInfrastructureRequest {
        HostmapInfrastructureRequest {
            child: None,
            conditional_formats: None,
            enrichments,
            filter: None,
            group_by: None,
            no_group_hosts: None,
            no_metric_hosts: None,
            node_type,
            request_type,
            style: None,
            _unparsed: false,
        }
    }

    pub fn child(
        mut self,
        value: crate::datadogV1_20270101::model::HostmapInfrastructureRequest,
    ) -> Self {
        self.child = Some(value);
        self
    }

    pub fn conditional_formats(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
    ) -> Self {
        self.conditional_formats = Some(value);
        self
    }

    pub fn filter(mut self, value: String) -> Self {
        self.filter = Some(value);
        self
    }

    pub fn group_by(
        mut self,
        value: Vec<crate::datadogV1_20270101::model::HostmapGroupBy>,
    ) -> Self {
        self.group_by = Some(value);
        self
    }

    pub fn no_group_hosts(mut self, value: bool) -> Self {
        self.no_group_hosts = Some(value);
        self
    }

    pub fn no_metric_hosts(mut self, value: bool) -> Self {
        self.no_metric_hosts = Some(value);
        self
    }

    pub fn style(mut self, value: crate::datadogV1_20270101::model::HostmapStyle) -> Self {
        self.style = Some(value);
        self
    }
}

impl<'de> Deserialize<'de> for HostmapInfrastructureRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HostmapInfrastructureRequestVisitor;
        impl<'a> Visitor<'a> for HostmapInfrastructureRequestVisitor {
            type Value = HostmapInfrastructureRequest;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut child: Option<
                    crate::datadogV1_20270101::model::HostmapInfrastructureRequest,
                > = None;
                let mut conditional_formats: Option<
                    Vec<crate::datadogV1_20270101::model::ThresholdFormattingRule>,
                > = None;
                let mut enrichments: Option<
                    Vec<crate::datadogV1_20270101::model::HostmapScalarFormulaRequest>,
                > = None;
                let mut filter: Option<String> = None;
                let mut group_by: Option<Vec<crate::datadogV1_20270101::model::HostmapGroupBy>> =
                    None;
                let mut no_group_hosts: Option<bool> = None;
                let mut no_metric_hosts: Option<bool> = None;
                let mut node_type: Option<crate::datadogV1_20270101::model::HostmapNodeType> = None;
                let mut request_type: Option<
                    crate::datadogV1_20270101::model::HostmapInfrastructureRequestRequestType,
                > = None;
                let mut style: Option<crate::datadogV1_20270101::model::HostmapStyle> = None;
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "child" => {
                            if v.is_null() {
                                continue;
                            }
                            child = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "conditional_formats" => {
                            if v.is_null() {
                                continue;
                            }
                            conditional_formats =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enrichments" => {
                            enrichments =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "filter" => {
                            if v.is_null() {
                                continue;
                            }
                            filter = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "group_by" => {
                            if v.is_null() {
                                continue;
                            }
                            group_by = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "no_group_hosts" => {
                            if v.is_null() {
                                continue;
                            }
                            no_group_hosts =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "no_metric_hosts" => {
                            if v.is_null() {
                                continue;
                            }
                            no_metric_hosts =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "node_type" => {
                            node_type = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _node_type) = node_type {
                                match _node_type {
                                    crate::datadogV1_20270101::model::HostmapNodeType::UnparsedObject(_node_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "request_type" => {
                            request_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _request_type) = request_type {
                                match _request_type {
                                    crate::datadogV1_20270101::model::HostmapInfrastructureRequestRequestType::UnparsedObject(_request_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "style" => {
                            if v.is_null() {
                                continue;
                            }
                            style = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            return Err(serde::de::Error::custom(
                                "Additional properties not allowed",
                            ));
                        }
                    }
                }
                let enrichments =
                    enrichments.ok_or_else(|| M::Error::missing_field("enrichments"))?;
                let node_type = node_type.ok_or_else(|| M::Error::missing_field("node_type"))?;
                let request_type =
                    request_type.ok_or_else(|| M::Error::missing_field("request_type"))?;

                let content = HostmapInfrastructureRequest {
                    child,
                    conditional_formats,
                    enrichments,
                    filter,
                    group_by,
                    no_group_hosts,
                    no_metric_hosts,
                    node_type,
                    request_type,
                    style,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(HostmapInfrastructureRequestVisitor)
    }
}
