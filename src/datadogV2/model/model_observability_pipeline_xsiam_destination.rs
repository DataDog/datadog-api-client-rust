// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The `xsiam` destination sends logs to Palo Alto Cortex XSIAM through its HTTP collector.
///
/// **Supported pipeline types:** logs
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineXsiamDestination {
    /// Configuration for buffer settings on destination components.
    #[serde(rename = "buffer")]
    pub buffer: Option<crate::datadogV2::model::ObservabilityPipelineBufferOptions>,
    /// Compression configuration for log events. Supports `gzip` and `zlib`.
    #[serde(rename = "compression")]
    pub compression:
        Option<crate::datadogV2::model::ObservabilityPipelineXsiamDestinationCompression>,
    /// XSIAM source identifier used when the event field set in `source_identifier_field` is absent.
    /// Use it when the incoming logs belong to one known source type.
    #[serde(rename = "default_source_identifier")]
    pub default_source_identifier: Option<String>,
    /// Encoding format for log events.
    #[serde(rename = "encoding")]
    pub encoding: crate::datadogV2::model::ObservabilityPipelineXsiamDestinationEncoding,
    /// Name of the environment variable or secret that holds the XSIAM HTTP collector endpoint URL.
    #[serde(rename = "endpoint_url_key")]
    pub endpoint_url_key: Option<String>,
    /// The unique identifier for this component.
    #[serde(rename = "id")]
    pub id: String,
    /// A list of component IDs whose output is used as the `input` for this component.
    #[serde(rename = "inputs")]
    pub inputs: Vec<String>,
    /// The name of the event field that holds the XSIAM source identifier.
    /// Its value is sent in the `Source-Identifier` HTTP header of each request.
    #[serde(rename = "source_identifier_field")]
    pub source_identifier_field: String,
    /// Configuration for enabling TLS encryption between the pipeline component and external services.
    #[serde(rename = "tls")]
    pub tls: Option<crate::datadogV2::model::ObservabilityPipelineTls>,
    /// Name of the environment variable or secret that holds the XSIAM authentication token.
    #[serde(rename = "token_key")]
    pub token_key: Option<String>,
    /// The destination type. The value should always be `xsiam`.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::ObservabilityPipelineXsiamDestinationType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineXsiamDestination {
    pub fn new(
        encoding: crate::datadogV2::model::ObservabilityPipelineXsiamDestinationEncoding,
        id: String,
        inputs: Vec<String>,
        source_identifier_field: String,
        type_: crate::datadogV2::model::ObservabilityPipelineXsiamDestinationType,
    ) -> ObservabilityPipelineXsiamDestination {
        ObservabilityPipelineXsiamDestination {
            buffer: None,
            compression: None,
            default_source_identifier: None,
            encoding,
            endpoint_url_key: None,
            id,
            inputs,
            source_identifier_field,
            tls: None,
            token_key: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn buffer(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineBufferOptions,
    ) -> Self {
        self.buffer = Some(value);
        self
    }

    pub fn compression(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineXsiamDestinationCompression,
    ) -> Self {
        self.compression = Some(value);
        self
    }

    pub fn default_source_identifier(mut self, value: String) -> Self {
        self.default_source_identifier = Some(value);
        self
    }

    pub fn endpoint_url_key(mut self, value: String) -> Self {
        self.endpoint_url_key = Some(value);
        self
    }

    pub fn tls(mut self, value: crate::datadogV2::model::ObservabilityPipelineTls) -> Self {
        self.tls = Some(value);
        self
    }

    pub fn token_key(mut self, value: String) -> Self {
        self.token_key = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineXsiamDestination {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineXsiamDestinationVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineXsiamDestinationVisitor {
            type Value = ObservabilityPipelineXsiamDestination;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut buffer: Option<
                    crate::datadogV2::model::ObservabilityPipelineBufferOptions,
                > = None;
                let mut compression: Option<
                    crate::datadogV2::model::ObservabilityPipelineXsiamDestinationCompression,
                > = None;
                let mut default_source_identifier: Option<String> = None;
                let mut encoding: Option<
                    crate::datadogV2::model::ObservabilityPipelineXsiamDestinationEncoding,
                > = None;
                let mut endpoint_url_key: Option<String> = None;
                let mut id: Option<String> = None;
                let mut inputs: Option<Vec<String>> = None;
                let mut source_identifier_field: Option<String> = None;
                let mut tls: Option<crate::datadogV2::model::ObservabilityPipelineTls> = None;
                let mut token_key: Option<String> = None;
                let mut type_: Option<
                    crate::datadogV2::model::ObservabilityPipelineXsiamDestinationType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "buffer" => {
                            if v.is_null() {
                                continue;
                            }
                            buffer = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _buffer) = buffer {
                                match _buffer {
                                    crate::datadogV2::model::ObservabilityPipelineBufferOptions::UnparsedObject(_buffer) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "compression" => {
                            if v.is_null() {
                                continue;
                            }
                            compression =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "default_source_identifier" => {
                            if v.is_null() {
                                continue;
                            }
                            default_source_identifier =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "encoding" => {
                            encoding = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _encoding) = encoding {
                                match _encoding {
                                    crate::datadogV2::model::ObservabilityPipelineXsiamDestinationEncoding::UnparsedObject(_encoding) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "endpoint_url_key" => {
                            if v.is_null() {
                                continue;
                            }
                            endpoint_url_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "inputs" => {
                            inputs = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "source_identifier_field" => {
                            source_identifier_field =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tls" => {
                            if v.is_null() {
                                continue;
                            }
                            tls = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "token_key" => {
                            if v.is_null() {
                                continue;
                            }
                            token_key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::ObservabilityPipelineXsiamDestinationType::UnparsedObject(_type_) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let encoding = encoding.ok_or_else(|| M::Error::missing_field("encoding"))?;
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let inputs = inputs.ok_or_else(|| M::Error::missing_field("inputs"))?;
                let source_identifier_field = source_identifier_field
                    .ok_or_else(|| M::Error::missing_field("source_identifier_field"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = ObservabilityPipelineXsiamDestination {
                    buffer,
                    compression,
                    default_source_identifier,
                    encoding,
                    endpoint_url_key,
                    id,
                    inputs,
                    source_identifier_field,
                    tls,
                    token_key,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineXsiamDestinationVisitor)
    }
}
