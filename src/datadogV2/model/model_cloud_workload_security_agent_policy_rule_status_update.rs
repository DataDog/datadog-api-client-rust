// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The new status of a rule in the policy
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CloudWorkloadSecurityAgentPolicyRuleStatusUpdate {
    /// The ID of the Agent rule
    #[serde(rename = "id")]
    pub id: String,
    /// The status of the rule in the policy. Setting `blocking`, or enabling a rule that has a `kill` or
    /// `network_filter` action,
    /// requires the `security_monitoring_cws_agent_rules_actions` permission.
    #[serde(rename = "status")]
    pub status: crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyRuleStatus,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CloudWorkloadSecurityAgentPolicyRuleStatusUpdate {
    pub fn new(
        id: String,
        status: crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyRuleStatus,
    ) -> CloudWorkloadSecurityAgentPolicyRuleStatusUpdate {
        CloudWorkloadSecurityAgentPolicyRuleStatusUpdate {
            id,
            status,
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

impl<'de> Deserialize<'de> for CloudWorkloadSecurityAgentPolicyRuleStatusUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CloudWorkloadSecurityAgentPolicyRuleStatusUpdateVisitor;
        impl<'a> Visitor<'a> for CloudWorkloadSecurityAgentPolicyRuleStatusUpdateVisitor {
            type Value = CloudWorkloadSecurityAgentPolicyRuleStatusUpdate;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut id: Option<String> = None;
                let mut status: Option<
                    crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyRuleStatus,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "id" => {
                            id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status" => {
                            status = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _status) = status {
                                match _status {
                                    crate::datadogV2::model::CloudWorkloadSecurityAgentPolicyRuleStatus::UnparsedObject(_status) => {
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
                let status = status.ok_or_else(|| M::Error::missing_field("status"))?;

                let content = CloudWorkloadSecurityAgentPolicyRuleStatusUpdate {
                    id,
                    status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CloudWorkloadSecurityAgentPolicyRuleStatusUpdateVisitor)
    }
}
