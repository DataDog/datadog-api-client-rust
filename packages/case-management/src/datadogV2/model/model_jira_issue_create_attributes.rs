// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// Jira issue creation attributes. Either set `template_id`, or set `jira_account_id`, `project_id`, and `issue_type_id`.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct JiraIssueCreateAttributes {
    /// Additional Jira fields. When `template_id` is set, these fields override the fields the template fills in.
    #[serde(rename = "fields")]
    pub fields: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// Jira issue type ID. Required unless `template_id` is set. Ignored when `template_id` is set.
    #[serde(rename = "issue_type_id")]
    pub issue_type_id: Option<String>,
    /// Jira account ID. Required unless `template_id` is set. Ignored when `template_id` is set.
    #[serde(rename = "jira_account_id")]
    pub jira_account_id: Option<String>,
    /// Jira project ID. Required unless `template_id` is set. Ignored when `template_id` is set.
    #[serde(rename = "project_id")]
    pub project_id: Option<String>,
    /// ID of the Jira integration template to create the issue from. The template supplies the Jira account, project, issue type, and fields. It must be a Jira template for cases, and the work item must be a case that doesn't already sync with another ticket.
    #[serde(rename = "template_id")]
    pub template_id: Option<uuid::Uuid>,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl JiraIssueCreateAttributes {
    pub fn new() -> JiraIssueCreateAttributes {
        JiraIssueCreateAttributes {
            fields: None,
            issue_type_id: None,
            jira_account_id: None,
            project_id: None,
            template_id: None,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn fields(mut self, value: std::collections::BTreeMap<String, serde_json::Value>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn issue_type_id(mut self, value: String) -> Self {
        self.issue_type_id = Some(value);
        self
    }

    pub fn jira_account_id(mut self, value: String) -> Self {
        self.jira_account_id = Some(value);
        self
    }

    pub fn project_id(mut self, value: String) -> Self {
        self.project_id = Some(value);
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

impl Default for JiraIssueCreateAttributes {
    fn default() -> Self {
        Self::new()
    }
}

impl<'de> Deserialize<'de> for JiraIssueCreateAttributes {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct JiraIssueCreateAttributesVisitor;
        impl<'a> Visitor<'a> for JiraIssueCreateAttributesVisitor {
            type Value = JiraIssueCreateAttributes;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut fields: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut issue_type_id: Option<String> = None;
                let mut jira_account_id: Option<String> = None;
                let mut project_id: Option<String> = None;
                let mut template_id: Option<uuid::Uuid> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "fields" => {
                            if v.is_null() {
                                continue;
                            }
                            fields = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "issue_type_id" => {
                            if v.is_null() {
                                continue;
                            }
                            issue_type_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "jira_account_id" => {
                            if v.is_null() {
                                continue;
                            }
                            jira_account_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "project_id" => {
                            if v.is_null() {
                                continue;
                            }
                            project_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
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

                let content = JiraIssueCreateAttributes {
                    fields,
                    issue_type_id,
                    jira_account_id,
                    project_id,
                    template_id,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(JiraIssueCreateAttributesVisitor)
    }
}
