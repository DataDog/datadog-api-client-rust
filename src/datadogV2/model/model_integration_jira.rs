// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Jira integration settings. Use `template_id` and `inbound_creation`; legacy sync fields are deprecated.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IntegrationJira {
    /// Deprecated: Auto-creation settings for Jira issues from work items. Use automation rules with `ROUTE_TO_INTEGRATION` instead.
    #[deprecated]
    #[serde(rename = "auto_creation")]
    pub auto_creation: Option<crate::datadogV2::model::IntegrationJiraAutoCreation>,
    /// Deprecated: Whether Jira integration is enabled. Use `template_id` and integration templates instead.
    #[deprecated]
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// Configuration for creating Datadog work items from incoming Jira issues using the project's pinned Jira integration template.
    #[serde(rename = "inbound_creation")]
    pub inbound_creation: Option<crate::datadogV2::model::IntegrationJiraInboundCreation>,
    /// Deprecated: Metadata for connecting a Work Management project to a Jira project. Use `template_id` and integration templates instead.
    #[deprecated]
    #[serde(rename = "metadata")]
    pub metadata: Option<crate::datadogV2::model::IntegrationJiraMetadata>,
    /// Deprecated: Synchronization configuration for Jira integration. Use `template_id` and integration templates instead.
    #[deprecated]
    #[serde(rename = "sync")]
    pub sync: Option<crate::datadogV2::model::IntegrationJiraSync>,
    /// Identifier of the Jira integration template pinned to this project as its default destination. Set to an empty string on update to clear the pin.
    #[serde(rename = "template_id")]
    pub template_id: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IntegrationJira {
    pub fn new() -> IntegrationJira {
        #[allow(deprecated)]
        IntegrationJira {
            auto_creation: None,
            enabled: None,
            inbound_creation: None,
            metadata: None,
            sync: None,
            template_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn auto_creation(
        mut self,
        value: crate::datadogV2::model::IntegrationJiraAutoCreation,
    ) -> Self {
        self.auto_creation = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn inbound_creation(
        mut self,
        value: crate::datadogV2::model::IntegrationJiraInboundCreation,
    ) -> Self {
        self.inbound_creation = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn metadata(mut self, value: crate::datadogV2::model::IntegrationJiraMetadata) -> Self {
        self.metadata = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn sync(mut self, value: crate::datadogV2::model::IntegrationJiraSync) -> Self {
        self.sync = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn template_id(mut self, value: String) -> Self {
        self.template_id = Some(value);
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

impl Default for IntegrationJira {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for IntegrationJira {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IntegrationJiraVisitor;
        impl<'a> Visitor<'a> for IntegrationJiraVisitor {
            type Value = IntegrationJira;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut auto_creation: Option<
                    crate::datadogV2::model::IntegrationJiraAutoCreation,
                > = None;
                let mut enabled: Option<bool> = None;
                let mut inbound_creation: Option<
                    crate::datadogV2::model::IntegrationJiraInboundCreation,
                > = None;
                let mut metadata: Option<crate::datadogV2::model::IntegrationJiraMetadata> = None;
                let mut sync: Option<crate::datadogV2::model::IntegrationJiraSync> = None;
                let mut template_id: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "auto_creation" => {
                            if v.is_null() {
                                continue;
                            }
                            auto_creation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "enabled" => {
                            if v.is_null() {
                                continue;
                            }
                            enabled = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "inbound_creation" => {
                            if v.is_null() {
                                continue;
                            }
                            inbound_creation =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "metadata" => {
                            if v.is_null() {
                                continue;
                            }
                            metadata = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sync" => {
                            if v.is_null() {
                                continue;
                            }
                            sync = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "template_id" => {
                            if v.is_null() {
                                continue;
                            }
                            template_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }

                #[allow(deprecated)]
                let content = IntegrationJira {
                    auto_creation,
                    enabled,
                    inbound_creation,
                    metadata,
                    sync,
                    template_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IntegrationJiraVisitor)
    }
}
