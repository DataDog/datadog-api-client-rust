// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Work item creation attributes
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CaseCreateAttributes {
    /// Key-value pairs of work item attributes. Each key maps to an array of string values, used for flexible metadata such as labels or tags.
    #[serde(rename = "attributes")]
    pub attributes: Option<std::collections::BTreeMap<String, Vec<String>>>,
    /// Work item custom attributes
    #[serde(rename = "custom_attributes")]
    pub custom_attributes:
        Option<std::collections::BTreeMap<String, crate::datadogV2::model::CustomAttributeValue>>,
    /// Description
    #[serde(rename = "description")]
    pub description: Option<String>,
    /// Insights attached to the work item when it is created.
    #[serde(rename = "insights")]
    pub insights: Option<Vec<crate::datadogV2::model::CaseInsight>>,
    /// Work item priority
    #[serde(rename = "priority")]
    pub priority: Option<crate::datadogV2::model::CasePriority>,
    /// Status of the work item. Must be one of the existing statuses for the work item's type.
    #[serde(rename = "status_name")]
    pub status_name: Option<String>,
    /// Title
    #[serde(rename = "title")]
    pub title: String,
    /// Work item type UUID. Use the project's `default_work_type_id` (from the project endpoints) when there is no preference.
    #[serde(rename = "type_id")]
    pub type_id: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl CaseCreateAttributes {
    pub fn new(title: String, type_id: String) -> CaseCreateAttributes {
        CaseCreateAttributes {
            attributes: None,
            custom_attributes: None,
            description: None,
            insights: None,
            priority: None,
            status_name: None,
            title,
            type_id,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn attributes(mut self, value: std::collections::BTreeMap<String, Vec<String>>) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn custom_attributes(
        mut self,
        value: std::collections::BTreeMap<String, crate::datadogV2::model::CustomAttributeValue>,
    ) -> Self {
        self.custom_attributes = Some(value);
        self
    }

    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }

    pub fn insights(mut self, value: Vec<crate::datadogV2::model::CaseInsight>) -> Self {
        self.insights = Some(value);
        self
    }

    pub fn priority(mut self, value: crate::datadogV2::model::CasePriority) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn status_name(mut self, value: String) -> Self {
        self.status_name = Some(value);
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

impl<'de> Deserialize<'de> for CaseCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct CaseCreateAttributesVisitor;
        impl<'a> Visitor<'a> for CaseCreateAttributesVisitor {
            type Value = CaseCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut attributes: Option<std::collections::BTreeMap<String, Vec<String>>> = None;
                let mut custom_attributes: Option<
                    std::collections::BTreeMap<
                        String,
                        crate::datadogV2::model::CustomAttributeValue,
                    >,
                > = None;
                let mut description: Option<String> = None;
                let mut insights: Option<Vec<crate::datadogV2::model::CaseInsight>> = None;
                let mut priority: Option<crate::datadogV2::model::CasePriority> = None;
                let mut status_name: Option<String> = None;
                let mut title: Option<String> = None;
                let mut type_id: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "attributes" => {
                            if v.is_null() {
                                continue;
                            }
                            attributes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "custom_attributes" => {
                            if v.is_null() {
                                continue;
                            }
                            custom_attributes =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "description" => {
                            if v.is_null() {
                                continue;
                            }
                            description =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "insights" => {
                            if v.is_null() {
                                continue;
                            }
                            insights = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "priority" => {
                            if v.is_null() {
                                continue;
                            }
                            priority = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _priority) = priority {
                                match _priority {
                                    crate::datadogV2::model::CasePriority::UnparsedObject(
                                        _priority,
                                    ) => {
                                        _unparsed = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        "status_name" => {
                            if v.is_null() {
                                continue;
                            }
                            status_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type_id" => {
                            type_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let title = title.ok_or_else(|| M::Error::missing_field("title"))?;
                let type_id = type_id.ok_or_else(|| M::Error::missing_field("type_id"))?;

                let content = CaseCreateAttributes {
                    attributes,
                    custom_attributes,
                    description,
                    insights,
                    priority,
                    status_name,
                    title,
                    type_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(CaseCreateAttributesVisitor)
    }
}
