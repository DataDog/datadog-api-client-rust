// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The content of a `CASE_CREATED` timeline cell, with the initial fields of the work item.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TimelineCellContentCaseCreated {
    /// The UUID of the user the work item was assigned to at creation.
    #[serde(rename = "assignee")]
    pub assignee: Option<String>,
    /// Key-value pairs of work item attributes. Each key maps to an array of string values, used for flexible metadata such as labels or tags.
    #[serde(rename = "attributes")]
    pub attributes: Option<std::collections::BTreeMap<String, Vec<String>>>,
    /// The key of the work item.
    #[serde(rename = "case_key")]
    pub case_key: String,
    /// The ID of the investigation notebook linked at creation.
    #[serde(rename = "notebook_id")]
    pub notebook_id: Option<i64>,
    /// The priority of the work item at creation.
    #[serde(rename = "priority")]
    pub priority: Option<String>,
    /// The ID of the work item this one was split from.
    #[serde(rename = "split_from_case_id")]
    pub split_from_case_id: Option<String>,
    /// The reason the work item was split from another.
    #[serde(rename = "split_reason")]
    pub split_reason: Option<String>,
    /// The status of the work item at creation.
    #[serde(rename = "status_name")]
    pub status_name: Option<String>,
    /// The title of the work item at creation.
    #[serde(rename = "title")]
    pub title: Option<String>,
    /// The work item type at creation.
    #[serde(rename = "type")]
    pub type_: Option<String>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TimelineCellContentCaseCreated {
    pub fn new(case_key: String) -> TimelineCellContentCaseCreated {
        TimelineCellContentCaseCreated {
            assignee: None,
            attributes: None,
            case_key,
            notebook_id: None,
            priority: None,
            split_from_case_id: None,
            split_reason: None,
            status_name: None,
            title: None,
            type_: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn assignee(mut self, value: String) -> Self {
        self.assignee = Some(value);
        self
    }

    pub fn attributes(mut self, value: std::collections::BTreeMap<String, Vec<String>>) -> Self {
        self.attributes = Some(value);
        self
    }

    pub fn notebook_id(mut self, value: i64) -> Self {
        self.notebook_id = Some(value);
        self
    }

    pub fn priority(mut self, value: String) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn split_from_case_id(mut self, value: String) -> Self {
        self.split_from_case_id = Some(value);
        self
    }

    pub fn split_reason(mut self, value: String) -> Self {
        self.split_reason = Some(value);
        self
    }

    pub fn status_name(mut self, value: String) -> Self {
        self.status_name = Some(value);
        self
    }

    pub fn title(mut self, value: String) -> Self {
        self.title = Some(value);
        self
    }

    pub fn type_(mut self, value: String) -> Self {
        self.type_ = Some(value);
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

impl<'de> Deserialize<'de> for TimelineCellContentCaseCreated {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TimelineCellContentCaseCreatedVisitor;
        impl<'a> Visitor<'a> for TimelineCellContentCaseCreatedVisitor {
            type Value = TimelineCellContentCaseCreated;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut assignee: Option<String> = None;
                let mut attributes: Option<std::collections::BTreeMap<String, Vec<String>>> = None;
                let mut case_key: Option<String> = None;
                let mut notebook_id: Option<i64> = None;
                let mut priority: Option<String> = None;
                let mut split_from_case_id: Option<String> = None;
                let mut split_reason: Option<String> = None;
                let mut status_name: Option<String> = None;
                let mut title: Option<String> = None;
                let mut type_: Option<String> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "assignee" => {
                            if v.is_null() {
                                continue;
                            }
                            assignee = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "attributes" => {
                            if v.is_null() {
                                continue;
                            }
                            attributes = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "case_key" => {
                            case_key = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "notebook_id" => {
                            if v.is_null() {
                                continue;
                            }
                            notebook_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "priority" => {
                            if v.is_null() {
                                continue;
                            }
                            priority = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "split_from_case_id" => {
                            if v.is_null() {
                                continue;
                            }
                            split_from_case_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "split_reason" => {
                            if v.is_null() {
                                continue;
                            }
                            split_reason =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "status_name" => {
                            if v.is_null() {
                                continue;
                            }
                            status_name =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "title" => {
                            if v.is_null() {
                                continue;
                            }
                            title = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "type" => {
                            if v.is_null() {
                                continue;
                            }
                            type_ = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        &_ => {
                            if let Ok(value) = serde_json::from_value(v.clone()) {
                                additional_properties.insert(k, value);
                            }
                        }
                    }
                }
                let case_key = case_key.ok_or_else(|| M::Error::missing_field("case_key"))?;

                let content = TimelineCellContentCaseCreated {
                    assignee,
                    attributes,
                    case_key,
                    notebook_id,
                    priority,
                    split_from_case_id,
                    split_reason,
                    status_name,
                    title,
                    type_,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TimelineCellContentCaseCreatedVisitor)
    }
}
