// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// ServiceNow ticket creation attributes. Either set `template_id`, or set `instance_name`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ServiceNowTicketCreateAttributes {
    /// ServiceNow assignment group. Ignored when `template_id` is set.
    #[serde(rename = "assignment_group")]
    pub assignment_group: Option<String>,
    /// ServiceNow instance name. Required unless `template_id` is set. Ignored when `template_id` is set.
    #[serde(rename = "instance_name")]
    pub instance_name: Option<String>,
    /// ID of the ServiceNow integration template to create the ticket from. The template supplies the instance, the assignment group, and the impact and urgency mapped from the case priority. It must be a ServiceNow template for cases, and the work item must be a case that doesn't already sync with another ticket.
    #[serde(rename = "template_id")]
    pub template_id: Option<uuid::Uuid>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl ServiceNowTicketCreateAttributes {
    pub fn new() -> ServiceNowTicketCreateAttributes {
        ServiceNowTicketCreateAttributes {
            assignment_group: None,
            instance_name: None,
            template_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn assignment_group(mut self, value: String) -> Self {
        self.assignment_group = Some(value);
        self
    }

    pub fn instance_name(mut self, value: String) -> Self {
        self.instance_name = Some(value);
        self
    }

    pub fn template_id(mut self, value: uuid::Uuid) -> Self {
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

impl Default for ServiceNowTicketCreateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for ServiceNowTicketCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ServiceNowTicketCreateAttributesVisitor;
        impl<'a> Visitor<'a> for ServiceNowTicketCreateAttributesVisitor {
            type Value = ServiceNowTicketCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut assignment_group: Option<String> = None;
                let mut instance_name: Option<String> = None;
                let mut template_id: Option<uuid::Uuid> = None;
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
                        "instance_name" => {
                            if v.is_null() {
                                continue;
                            }
                            instance_name =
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

                let content = ServiceNowTicketCreateAttributes {
                    assignment_group,
                    instance_name,
                    template_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(ServiceNowTicketCreateAttributesVisitor)
    }
}
