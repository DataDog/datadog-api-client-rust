// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// ServiceNow integration settings. Use `template_id`; legacy sync fields are deprecated.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IntegrationServiceNow {
    /// Deprecated: Assignment group. Use `template_id` and integration templates instead.
    #[deprecated]
    #[serde(rename = "assignment_group")]
    pub assignment_group: Option<String>,
    /// Deprecated: Auto-creation settings for ServiceNow incidents from work items. Use automation rules with `ROUTE_TO_INTEGRATION` instead.
    #[deprecated]
    #[serde(rename = "auto_creation")]
    pub auto_creation: Option<crate::datadogV2::model::IntegrationServiceNowAutoCreation>,
    /// Deprecated: Whether ServiceNow integration is enabled. Use `template_id` and integration templates instead.
    #[deprecated]
    #[serde(rename = "enabled")]
    pub enabled: Option<bool>,
    /// Deprecated: ServiceNow instance name. Use `template_id` and integration templates instead.
    #[deprecated]
    #[serde(rename = "instance_name")]
    pub instance_name: Option<String>,
    /// Deprecated: Synchronization configuration for ServiceNow integration. Use `template_id` and integration templates instead.
    #[deprecated]
    #[serde(rename = "sync_config")]
    pub sync_config: Option<crate::datadogV2::model::IntegrationServiceNowSyncConfig>,
    /// Identifier of the ServiceNow integration template pinned to this project as its default destination. Set to an empty string on update to clear the pin.
    #[serde(rename = "template_id")]
    pub template_id: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl IntegrationServiceNow {
    pub fn new() -> IntegrationServiceNow {
        #[allow(deprecated)]
        IntegrationServiceNow {
            assignment_group: None,
            auto_creation: None,
            enabled: None,
            instance_name: None,
            sync_config: None,
            template_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    #[allow(deprecated)]
    pub fn assignment_group(mut self, value: String) -> Self {
        self.assignment_group = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn auto_creation(
        mut self,
        value: crate::datadogV2::model::IntegrationServiceNowAutoCreation,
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
    pub fn instance_name(mut self, value: String) -> Self {
        self.instance_name = Some(value);
        self
    }

    #[allow(deprecated)]
    pub fn sync_config(
        mut self,
        value: crate::datadogV2::model::IntegrationServiceNowSyncConfig,
    ) -> Self {
        self.sync_config = Some(value);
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

impl Default for IntegrationServiceNow {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for IntegrationServiceNow {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct IntegrationServiceNowVisitor;
        impl<'a> Visitor<'a> for IntegrationServiceNowVisitor {
            type Value = IntegrationServiceNow;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut assignment_group: Option<String> = None;
                let mut auto_creation: Option<
                    crate::datadogV2::model::IntegrationServiceNowAutoCreation,
                > = None;
                let mut enabled: Option<bool> = None;
                let mut instance_name: Option<String> = None;
                let mut sync_config: Option<
                    crate::datadogV2::model::IntegrationServiceNowSyncConfig,
                > = None;
                let mut template_id: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "assignment_group" => {
                            if v.is_null() {
                                continue;
                            }
                            assignment_group =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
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
                        "instance_name" => {
                            if v.is_null() {
                                continue;
                            }
                            instance_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "sync_config" => {
                            if v.is_null() {
                                continue;
                            }
                            sync_config =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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
                let content = IntegrationServiceNow {
                    assignment_group,
                    auto_creation,
                    enabled,
                    instance_name,
                    sync_config,
                    template_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(IntegrationServiceNowVisitor)
    }
}
