// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::{Deserialize, Deserializer, Serialize};

/// Restricts which clients may connect, based on the identities in their TLS certificate. Checks run during the TLS handshake, after the client certificate chain is validated against `ca_file`, and never relax that validation.
/// Requires `verify_certificate: true` and `ca_file`. Set exactly one of `allowlist_file` or `allowlist`.
/// When `client_identity` is set, the Worker closes each connection after 300 seconds by default, so that clients removed from the allowlist are disconnected. On `splunk_tcp` sources, `max_connection_duration_secs` overrides this default.
/// Requires Observability Pipelines Worker 2.27 or later.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ObservabilityPipelineClientIdentity {
    ObservabilityPipelineClientIdentityWithAllowlistFile(
        Box<crate::datadogV2::model::ObservabilityPipelineClientIdentityWithAllowlistFile>,
    ),
    ObservabilityPipelineClientIdentityWithInlineAllowlist(
        Box<crate::datadogV2::model::ObservabilityPipelineClientIdentityWithInlineAllowlist>,
    ),
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl<'de> Deserialize<'de> for ObservabilityPipelineClientIdentity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value: serde_json::Value = Deserialize::deserialize(deserializer)?;
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::ObservabilityPipelineClientIdentityWithAllowlistFile>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ObservabilityPipelineClientIdentity::ObservabilityPipelineClientIdentityWithAllowlistFile(_v));
            }
        }
        if let Ok(_v) = serde_json::from_value::<
            Box<crate::datadogV2::model::ObservabilityPipelineClientIdentityWithInlineAllowlist>,
        >(value.clone())
        {
            if !_v._unparsed {
                return Ok(ObservabilityPipelineClientIdentity::ObservabilityPipelineClientIdentityWithInlineAllowlist(_v));
            }
        }

        return Ok(ObservabilityPipelineClientIdentity::UnparsedObject(
            crate::datadog::UnparsedObject { value },
        ));
    }
}
