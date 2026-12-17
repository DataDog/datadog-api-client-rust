// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The `splunk_tcp` source receives logs from a Splunk Universal Forwarder over TCP.
/// TLS is supported for secure transmission.
///
/// **Supported pipeline types:** logs
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ObservabilityPipelineSplunkTcpSource {
    /// Name of the environment variable or secret that holds the listen address for the Splunk TCP receiver.
    #[serde(rename = "address_key")]
    pub address_key: Option<String>,
    /// The unique identifier for this component. Used in other parts of the pipeline to reference this component (for example, as the `input` to downstream components).
    #[serde(rename = "id")]
    pub id: String,
    /// Maximum duration, in seconds, that a connection can remain open before it is closed. When unset, connections can remain open indefinitely. With `tls.client_identity` set, it defaults to 300 seconds instead and must be between 30 and 86400 seconds.
    #[serde(rename = "max_connection_duration_secs")]
    pub max_connection_duration_secs: Option<i64>,
    /// Configuration for enabling TLS encryption between the pipeline component and external connecting clients, or mutual TLS when `verify_certificate` is `true`. Mutual TLS also enables an optional allowlist of client certificate identities.
    #[serde(rename = "tls")]
    pub tls: Option<crate::datadogV2::model::ObservabilityPipelineMtlsServerTlsWithClientIdentity>,
    /// The source type. Always `splunk_tcp`.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::ObservabilityPipelineSplunkTcpSourceType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ObservabilityPipelineSplunkTcpSource {
    pub fn new(
        id: String,
        type_: crate::datadogV2::model::ObservabilityPipelineSplunkTcpSourceType,
    ) -> ObservabilityPipelineSplunkTcpSource {
        ObservabilityPipelineSplunkTcpSource {
            address_key: None,
            id,
            max_connection_duration_secs: None,
            tls: None,
            type_,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn address_key(mut self, value: String) -> Self {
        self.address_key = Some(value);
        self
    }

    pub fn max_connection_duration_secs(mut self, value: i64) -> Self {
        self.max_connection_duration_secs = Some(value);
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

impl<'de> Deserialize<'de> for ObservabilityPipelineSplunkTcpSource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ObservabilityPipelineSplunkTcpSourceVisitor;
        impl<'a> Visitor<'a> for ObservabilityPipelineSplunkTcpSourceVisitor {
            type Value = ObservabilityPipelineSplunkTcpSource;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut address_key: Option<String> = None;
                let mut id: Option<String> = None;
                let mut max_connection_duration_secs: Option<i64> = None;
                let mut tls: Option<
                    crate::datadogV2::model::ObservabilityPipelineMtlsServerTlsWithClientIdentity,
                > = None;
                let mut type_: Option<
                    crate::datadogV2::model::ObservabilityPipelineSplunkTcpSourceType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "address_key" => {
                            if v.is_null() {
                                continue;
                            }
                            address_key =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_connection_duration_secs" => {
                            if v.is_null() {
                                continue;
                            }
                            max_connection_duration_secs =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                                    crate::datadogV2::model::ObservabilityPipelineSplunkTcpSourceType::UnparsedObject(_type_) => {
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

                let content = ObservabilityPipelineSplunkTcpSource {
                    address_key,
                    id,
                    max_connection_duration_secs,
                    tls,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ObservabilityPipelineSplunkTcpSourceVisitor)
    }
}
