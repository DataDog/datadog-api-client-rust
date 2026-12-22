// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::skip_serializing_none;
use std::fmt::{self, Formatter};

/// The action to take when the ticket creation rule matches a finding. The action needs a `project_id`, an `integration_template_id`, or both.
#[non_exhaustive]
#[skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TicketCreationRuleActionResponse {
    /// The UUID of the default assignee for created tickets.
    #[serde(rename = "assignee_id")]
    pub assignee_id: Option<uuid::Uuid>,
    /// The reason the rule was automatically disabled by the system due to a ticketing integration error.
    #[serde(rename = "auto_disabled_reason")]
    pub auto_disabled_reason: Option<String>,
    /// Target-specific fields of the ticket to create.
    ///
    /// For `target: jira`, the custom fields of the Jira issue. For the list of available fields, see [Jira documentation](<https://developer.atlassian.com/cloud/jira/platform/rest/v2/api-group-issues/#api-rest-api-2-issue-createmeta-projectidorkey-issuetypes-issuetypeid-get>).
    ///
    /// For `target: linear`, the optional keys `linear_project_id` (string, the identifier of the Linear project the issue is created in) and `linear_label_ids` (array of strings, the identifiers of the Linear labels applied to the issue).
    ///
    /// For `target: servicenow`, must be empty.
    #[serde(rename = "fields")]
    pub fields: Option<std::collections::BTreeMap<String, serde_json::Value>>,
    /// The UUID of the integration template used to create the tickets: a Jira template for `target: jira`, a Linear template for `target: linear`, or a ServiceNow template for `target: servicenow`. Not supported for `target: case_management`. To set up integration templates, see [Third-party tickets](<https://docs.datadoghq.com/incident_response/work_management/notifications_integrations/#third-party-tickets>). Required when `project_id` is not set. Datadog checks the template when the rule creates tickets, not when the rule is saved: if the template doesn't exist, was deleted, is for another integration, or isn't a case template, Datadog disables the rule and sets `auto_disabled_reason`.
    #[serde(rename = "integration_template_id")]
    pub integration_template_id: Option<uuid::Uuid>,
    /// The maximum number of tickets the rule may create per day. If exceeded, one final ticket will be created, explaining the limit was hit and link back to the responsible rule.
    #[serde(rename = "max_tickets_per_day")]
    pub max_tickets_per_day: i64,
    /// The UUID of the Datadog Work Management project in which the cases are created. Without `integration_template_id`, Jira, Linear, and ServiceNow tickets are created from the project's default integration template for `target`, so the project must have one. To set a project's default integration template, see [Third-party tickets](<https://docs.datadoghq.com/incident_response/work_management/notifications_integrations/#third-party-tickets>). Required when `integration_template_id` is not set or `target` is `case_management`. If not set, the cases are created in the Security Findings project (`SECFIND`), which Datadog creates on first use. If the project doesn't exist or has no default integration template for `target`, Datadog disables the rule and sets `auto_disabled_reason`.
    #[serde(rename = "project_id")]
    pub project_id: Option<uuid::Uuid>,
    /// The ticketing system to create tickets in. `case_management` is Datadog Work Management, formerly called Case Management. `linear` is not available on the Government sites (US1-FED and US2-FED).
    #[serde(rename = "target")]
    pub target: crate::datadogV2::model::TicketCreationTarget,
    #[serde(flatten)]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
    #[serde(skip)]
    #[serde(default)]
    pub(crate) _unparsed: bool,
}

impl TicketCreationRuleActionResponse {
    pub fn new(
        max_tickets_per_day: i64,
        target: crate::datadogV2::model::TicketCreationTarget,
    ) -> TicketCreationRuleActionResponse {
        TicketCreationRuleActionResponse {
            assignee_id: None,
            auto_disabled_reason: None,
            fields: None,
            integration_template_id: None,
            max_tickets_per_day,
            project_id: None,
            target,
            additional_properties: std::collections::BTreeMap::new(),
            _unparsed: false,
        }
    }

    pub fn assignee_id(mut self, value: uuid::Uuid) -> Self {
        self.assignee_id = Some(value);
        self
    }

    pub fn auto_disabled_reason(mut self, value: String) -> Self {
        self.auto_disabled_reason = Some(value);
        self
    }

    pub fn fields(mut self, value: std::collections::BTreeMap<String, serde_json::Value>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn integration_template_id(mut self, value: uuid::Uuid) -> Self {
        self.integration_template_id = Some(value);
        self
    }

    pub fn project_id(mut self, value: uuid::Uuid) -> Self {
        self.project_id = Some(value);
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

impl<'de> Deserialize<'de> for TicketCreationRuleActionResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct TicketCreationRuleActionResponseVisitor;
        impl<'a> Visitor<'a> for TicketCreationRuleActionResponseVisitor {
            type Value = TicketCreationRuleActionResponse;

            fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
                f.write_str("a mapping")
            }

            fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
            where
                M: MapAccess<'a>,
            {
                let mut assignee_id: Option<uuid::Uuid> = None;
                let mut auto_disabled_reason: Option<String> = None;
                let mut fields: Option<std::collections::BTreeMap<String, serde_json::Value>> =
                    None;
                let mut integration_template_id: Option<uuid::Uuid> = None;
                let mut max_tickets_per_day: Option<i64> = None;
                let mut project_id: Option<uuid::Uuid> = None;
                let mut target: Option<crate::datadogV2::model::TicketCreationTarget> = None;
                let mut additional_properties: std::collections::BTreeMap<
                    String,
                    serde_json::Value,
                > = std::collections::BTreeMap::new();
                let mut _unparsed = false;

                while let Some((k, v)) = map.next_entry::<String, serde_json::Value>()? {
                    match k.as_str() {
                        "assignee_id" => {
                            if v.is_null() {
                                continue;
                            }
                            assignee_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "auto_disabled_reason" => {
                            if v.is_null() {
                                continue;
                            }
                            auto_disabled_reason =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "fields" => {
                            if v.is_null() {
                                continue;
                            }
                            fields = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "integration_template_id" => {
                            if v.is_null() {
                                continue;
                            }
                            integration_template_id =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "max_tickets_per_day" => {
                            max_tickets_per_day =
                                Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "project_id" => {
                            if v.is_null() {
                                continue;
                            }
                            project_id = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                        }
                        "target" => {
                            target = Some(serde_json::from_value(v).map_err(M::Error::custom)?);
                            if let Some(ref _target) = target {
                                match _target {
                                    crate::datadogV2::model::TicketCreationTarget::UnparsedObject(_target) => {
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
                let max_tickets_per_day = max_tickets_per_day
                    .ok_or_else(|| M::Error::missing_field("max_tickets_per_day"))?;
                let target = target.ok_or_else(|| M::Error::missing_field("target"))?;

                let content = TicketCreationRuleActionResponse {
                    assignee_id,
                    auto_disabled_reason,
                    fields,
                    integration_template_id,
                    max_tickets_per_day,
                    project_id,
                    target,
                    additional_properties,
                    _unparsed,
                };

                Ok(content)
            }
        }

        deserializer.deserialize_any(TicketCreationRuleActionResponseVisitor)
    }
}
