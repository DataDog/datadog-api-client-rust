// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Details for a threat intelligence content pack.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SecurityMonitoringContentPackThreatIntelDetails {
    /// The activation status of a content pack.
    #[serde(rename = "cp_activation")]
    pub cp_activation: crate::datadogV2::model::SecurityMonitoringContentPackActivation,
    /// Timestamp bucket indicating when logs were last collected.
    #[serialize_always]
    #[serde(rename = "data_last_seen")]
    pub data_last_seen:
        Option<crate::datadogV2::model::SecurityMonitoringContentPackTimestampBucket>,
    /// The installation status of the related integration.
    #[serialize_always]
    #[serde(rename = "integration_installed_status")]
    pub integration_installed_status:
        Option<crate::datadogV2::model::SecurityMonitoringContentPackIntegrationStatus>,
    /// Type for threat intelligence content pack details.
    #[serde(rename = "type")]
    pub type_: crate::datadogV2::model::SecurityMonitoringContentPackThreatIntelDetailsType,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl SecurityMonitoringContentPackThreatIntelDetails {
    pub fn new(
        cp_activation: crate::datadogV2::model::SecurityMonitoringContentPackActivation,
        data_last_seen: Option<
            crate::datadogV2::model::SecurityMonitoringContentPackTimestampBucket,
        >,
        integration_installed_status: Option<
            crate::datadogV2::model::SecurityMonitoringContentPackIntegrationStatus,
        >,
        type_: crate::datadogV2::model::SecurityMonitoringContentPackThreatIntelDetailsType,
    ) -> SecurityMonitoringContentPackThreatIntelDetails {
        SecurityMonitoringContentPackThreatIntelDetails {
            cp_activation,
            data_last_seen,
            integration_installed_status,
            type_,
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

impl<'de> Deserialize<'de> for SecurityMonitoringContentPackThreatIntelDetails {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct SecurityMonitoringContentPackThreatIntelDetailsVisitor;
        impl<'a> Visitor<'a> for SecurityMonitoringContentPackThreatIntelDetailsVisitor {
            type Value = SecurityMonitoringContentPackThreatIntelDetails;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut cp_activation: Option<
                    crate::datadogV2::model::SecurityMonitoringContentPackActivation,
                > = None;
                let mut data_last_seen: Option<
                    Option<crate::datadogV2::model::SecurityMonitoringContentPackTimestampBucket>,
                > = None;
                let mut integration_installed_status: Option<
                    Option<crate::datadogV2::model::SecurityMonitoringContentPackIntegrationStatus>,
                > = None;
                let mut type_: Option<
                    crate::datadogV2::model::SecurityMonitoringContentPackThreatIntelDetailsType,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "cp_activation" => {
                            cp_activation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _cp_activation) = cp_activation {
                                match _cp_activation {
                                    crate::datadogV2::model::SecurityMonitoringContentPackActivation::UnparsedObject(_cp_activation) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "data_last_seen" => {
                            data_last_seen =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _data_last_seen) = data_last_seen {
                                match _data_last_seen {
                                    Some(crate::datadogV2::model::SecurityMonitoringContentPackTimestampBucket::UnparsedObject(_data_last_seen)) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "integration_installed_status" => {
                            integration_installed_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _integration_installed_status) =
                                integration_installed_status
                            {
                                match _integration_installed_status {
                                    Some(crate::datadogV2::model::SecurityMonitoringContentPackIntegrationStatus::UnparsedObject(_integration_installed_status)) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "type" => {
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _type_) = type_ {
                                match _type_ {
                                    crate::datadogV2::model::SecurityMonitoringContentPackThreatIntelDetailsType::UnparsedObject(_type_) => {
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
                let cp_activation =
                    cp_activation.ok_or_else(|| M::Error::missing_field("cp_activation"))?;
                let data_last_seen =
                    data_last_seen.ok_or_else(|| M::Error::missing_field("data_last_seen"))?;
                let integration_installed_status = integration_installed_status
                    .ok_or_else(|| M::Error::missing_field("integration_installed_status"))?;
                let type_ = type_.ok_or_else(|| M::Error::missing_field("type_"))?;

                let content = SecurityMonitoringContentPackThreatIntelDetails {
                    cp_activation,
                    data_last_seen,
                    integration_installed_status,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(SecurityMonitoringContentPackThreatIntelDetailsVisitor)
    }
}
