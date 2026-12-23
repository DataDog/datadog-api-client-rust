// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Follow-up routing information for the incident's organization.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IncidentFollowUpModeMeta {
    /// The follow-up mode for the incident's organization. `legacy` means the organization uses incident todos. `external` means it uses follow-up drafts and linked work items.
    #[serde(rename = "follow_up_mode")]
    pub follow_up_mode: Option<crate::datadogV2::model::IncidentFollowUpMode>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IncidentFollowUpModeMeta {
    pub fn new() -> IncidentFollowUpModeMeta {
        IncidentFollowUpModeMeta {
            follow_up_mode: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn follow_up_mode(mut self, value: crate::datadogV2::model::IncidentFollowUpMode) -> Self {
        self.follow_up_mode = Some(value);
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

impl Default for IncidentFollowUpModeMeta {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for IncidentFollowUpModeMeta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IncidentFollowUpModeMetaVisitor;
        impl<'a> Visitor<'a> for IncidentFollowUpModeMetaVisitor {
            type Value = IncidentFollowUpModeMeta;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut follow_up_mode: Option<crate::datadogV2::model::IncidentFollowUpMode> =
                    None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "follow_up_mode" => {
                            if v.is_null() {
                                continue;
                            }
                            follow_up_mode =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _follow_up_mode) = follow_up_mode {
                                match _follow_up_mode {
                                    crate::datadogV2::model::IncidentFollowUpMode::UnparsedObject(_follow_up_mode) => {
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

                let content = IncidentFollowUpModeMeta {
                    follow_up_mode,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IncidentFollowUpModeMetaVisitor)
    }
}
