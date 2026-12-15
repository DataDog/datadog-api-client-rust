// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The preview result for a single finding type.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FindingNotificationPreviewResult {
    /// The type of security finding that the notification rule applies to.
    #[serde(rename = "finding_type")]
    pub finding_type: crate::datadogV2::model::FindingNotificationRuleFindingType,
    /// The notification status for the given finding type. `success` means a matching finding was found and the test notification was queued. `default` means no matching finding was found and a placeholder test notification was queued instead. `error` means the test notification couldn't be built or queued. A queued notification can still fail to reach its target later; the response doesn't report it.
    #[serde(rename = "notification_status")]
    pub notification_status: crate::datadogV2::model::FindingNotificationPreviewStatus,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl FindingNotificationPreviewResult {
    pub fn new(
        finding_type: crate::datadogV2::model::FindingNotificationRuleFindingType,
        notification_status: crate::datadogV2::model::FindingNotificationPreviewStatus,
    ) -> FindingNotificationPreviewResult {
        FindingNotificationPreviewResult {
            finding_type,
            notification_status,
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

impl<'de> Deserialize<'de> for FindingNotificationPreviewResult {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct FindingNotificationPreviewResultVisitor;
        impl<'a> Visitor<'a> for FindingNotificationPreviewResultVisitor {
            type Value = FindingNotificationPreviewResult;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut finding_type: Option<
                    crate::datadogV2::model::FindingNotificationRuleFindingType,
                > = None;
                let mut notification_status: Option<
                    crate::datadogV2::model::FindingNotificationPreviewStatus,
                > = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "finding_type" => {
                            finding_type =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _finding_type) = finding_type {
                                match _finding_type {
                                    crate::datadogV2::model::FindingNotificationRuleFindingType::UnparsedObject(_finding_type) => {
                                        _unparsed = true;
                                    },
                                    _ => {}
                                }
                            }
                        }
                        "notification_status" => {
                            notification_status =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _notification_status) = notification_status {
                                match _notification_status {
                                    crate::datadogV2::model::FindingNotificationPreviewStatus::UnparsedObject(_notification_status) => {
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
                let finding_type =
                    finding_type.ok_or_else(|| M::Error::missing_field("finding_type"))?;
                let notification_status = notification_status
                    .ok_or_else(|| M::Error::missing_field("notification_status"))?;

                let content = FindingNotificationPreviewResult {
                    finding_type,
                    notification_status,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(FindingNotificationPreviewResultVisitor)
    }
}
