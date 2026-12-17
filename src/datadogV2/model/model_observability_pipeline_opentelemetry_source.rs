// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The `opentelemetry` source receives telemetry data using the OpenTelemetry Protocol (OTLP) over gRPC and HTTP.
///
/// **Supported pipeline types:** logs, metrics, traces
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineOpentelemetrySource {
    /// Environment variable name containing the gRPC server address for receiving OTLP data. Must be a valid environment variable name (alphanumeric characters and underscores only).
    #[serde(rename = "grpc_address_key")]
    pub grpc_address_key: Option<String>,
    /// Settings for the HTTP listener of the `opentelemetry` source. Only supported in logs pipelines;
    /// does not apply to OTLP over gRPC. Requires Observability Pipelines Worker 2.27.0 or later.
    #[serde(rename = "http")]
    pub http: Option<crate::datadogV2::model::ObservabilityPipelineOpentelemetrySourceHttp>,
    /// Environment variable name containing the HTTP server address for receiving OTLP data. Must be a valid environment variable name (alphanumeric characters and underscores only).
    #[serde(rename = "http_address_key")]
    pub http_address_key: Option<String>,
    /// The unique identifier for this component. Used in other parts of the pipeline to reference this component (for example, as the `input` to downstream components).
    #[serde(rename = "id")]
    pub id: String,
    /// Configuration for enabling TLS encryption between the pipeline component and external connecting clients, or mutual TLS when `verify_certificate` is `true`. Mutual TLS also enables an optional allowlist of client certificate identities.
    #[serde(rename = "tls")]
    pub tls: Option<crate::datadogV2::model::ObservabilityPipelineMtlsServerTlsWithClientIdentity>,
    /// The source type. The value should always be `opentelemetry`.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::ObservabilityPipelineOpentelemetrySourceType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineOpentelemetrySource {
    pub fn new(
        id: String,
        type_: crate::datadogV2::model::ObservabilityPipelineOpentelemetrySourceType,
    ) -> ObservabilityPipelineOpentelemetrySource {
        ObservabilityPipelineOpentelemetrySource {
            grpc_address_key: None,
            http: None,
            http_address_key: None,
            id,
            tls: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn grpc_address_key(mut self, value: String) -> Self {
        self.grpc_address_key = Some(value);
        self
    }

    pub fn http(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineOpentelemetrySourceHttp,
    ) -> Self {
        self.http = Some(value);
        self
    }

    pub fn http_address_key(mut self, value: String) -> Self {
        self.http_address_key = Some(value);
        self
    }

    pub fn tls(
        mut self,
        value: crate::datadogV2::model::ObservabilityPipelineMtlsServerTlsWithClientIdentity,
    ) -> Self {
        self.tls = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineOpentelemetrySource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineOpentelemetrySourceVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineOpentelemetrySourceVisitor {
            type Value = ObservabilityPipelineOpentelemetrySource;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut grpc_address_key: Option<String> = None;
                let mut http: Option<
                    crate::datadogV2::model::ObservabilityPipelineOpentelemetrySourceHttp,
                > = None;
                let mut http_address_key: Option<String> = None;
                let mut id: Option<String> = None;
                let mut tls: Option<
                    crate::datadogV2::model::ObservabilityPipelineMtlsServerTlsWithClientIdentity,
                > = None;
                let mut type_: Option<
                    crate::datadogV2::model::ObservabilityPipelineOpentelemetrySourceType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "grpc_address_key" => {
                            if v.is_null() {
                                continue;
                            }
                            grpc_address_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "http" => {
                            if v.is_null() {
                                continue;
                            }
                            http = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "http_address_key" => {
                            if v.is_null() {
                                continue;
                            }
                            http_address_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "tls" => {
                            if v.is_null() {
                                continue;
                            }
                            tls = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::ObservabilityPipelineOpentelemetrySourceType::UnparsedObject(_type_) => {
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
                let id = id.ok_or_else(|| M::Error::missing_field("id"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = ObservabilityPipelineOpentelemetrySource {
                    grpc_address_key,
                    http,
                    http_address_key,
                    id,
                    tls,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineOpentelemetrySourceVisitor)
    }
}
