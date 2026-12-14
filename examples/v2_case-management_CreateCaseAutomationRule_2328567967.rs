// Create an automation rule with integration template routing returns "Created"
// response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_case_management::CaseManagementAPI;
use datadog_api_client::datadogV2::model::AutomationRuleAction;
use datadog_api_client::datadogV2::model::AutomationRuleActionData;
use datadog_api_client::datadogV2::model::AutomationRuleActionType;
use datadog_api_client::datadogV2::model::AutomationRuleCreate;
use datadog_api_client::datadogV2::model::AutomationRuleCreateAttributes;
use datadog_api_client::datadogV2::model::AutomationRuleCreateRequest;
use datadog_api_client::datadogV2::model::AutomationRuleTrigger;
use datadog_api_client::datadogV2::model::AutomationRuleTriggerData;
use datadog_api_client::datadogV2::model::AutomationRuleTriggerType;
use datadog_api_client::datadogV2::model::CaseAutomationRuleResourceType;
use datadog_api_client::datadogV2::model::CaseAutomationRuleState;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = AutomationRuleCreateRequest::new(AutomationRuleCreate::new(
        AutomationRuleCreateAttributes::new(
            AutomationRuleAction::new(
                AutomationRuleActionData::new().template_id(
                    Uuid::parse_str("8c6a4d6e-3f2b-4c1a-9e7d-2b5f0a1c9d84").expect("invalid UUID"),
                ),
                AutomationRuleActionType::ROUTE_TO_INTEGRATION,
            ),
            "Route critical work items to Jira".to_string(),
            AutomationRuleTrigger::new(AutomationRuleTriggerType::CASE_UPDATED)
                .data(AutomationRuleTriggerData::new()),
        )
        .query("priority:P1".to_string())
        .state(CaseAutomationRuleState::ENABLED),
        CaseAutomationRuleResourceType::RULE,
    ));
    let configuration = datadog::Configuration::new();
    let api = CaseManagementAPI::with_config(configuration);
    let resp = api
        .create_case_automation_rule("project_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
