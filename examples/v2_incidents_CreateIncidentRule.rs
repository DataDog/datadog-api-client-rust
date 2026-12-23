// Create an incident rule returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentRuleCondition;
use datadog_api_client::datadogV2::model::IncidentRuleDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentRuleDataRequest;
use datadog_api_client::datadogV2::model::IncidentRuleExecutionType;
use datadog_api_client::datadogV2::model::IncidentRuleQueryCondition;
use datadog_api_client::datadogV2::model::IncidentRuleRequest;
use datadog_api_client::datadogV2::model::IncidentRuleTaskIDType;
use datadog_api_client::datadogV2::model::IncidentRuleTriggerType;
use datadog_api_client::datadogV2::model::IncidentRuleType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentRuleRequest::new(IncidentRuleDataRequest::new(
        IncidentRuleDataAttributesRequest::new(
            IncidentRuleQueryCondition::new()
                .normalized_query(Some("severity:SEV-1".to_string()))
                .raw_query(Some("severity:SEV-1".to_string())),
            1,
            true,
            IncidentRuleExecutionType::SINGLE_EXECUTION,
            IncidentRuleTaskIDType::NOTIFY_INCIDENT_HANDLES_JOB,
            "{}".to_string(),
        )
        .conditions(vec![IncidentRuleCondition::new(
            "severity".to_string(),
            vec!["SEV-1".to_string(), "SEV-2".to_string()],
        )])
        .incident_type_uuid(Some(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
        ))
        .match_any_condition(false)
        .trigger(IncidentRuleTriggerType::INCIDENT_CREATED_TRIGGER),
        IncidentRuleType::INCIDENT_RULES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_incident_rule", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api.create_incident_rule(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
