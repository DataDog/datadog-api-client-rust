// Update an incident rule returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentRuleCondition;
use datadog_api_client::datadogV2::model::IncidentRulePatchDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentRulePatchDataRequest;
use datadog_api_client::datadogV2::model::IncidentRulePatchRequest;
use datadog_api_client::datadogV2::model::IncidentRuleQueryCondition;
use datadog_api_client::datadogV2::model::IncidentRuleTriggerType;
use datadog_api_client::datadogV2::model::IncidentRuleType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentRulePatchRequest::new(
        IncidentRulePatchDataRequest::new(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            IncidentRuleType::INCIDENT_RULES,
        )
        .attributes(
            IncidentRulePatchDataAttributesRequest::new()
                .condition(
                    IncidentRuleQueryCondition::new()
                        .normalized_query(Some("severity:SEV-1".to_string()))
                        .raw_query(Some("severity:SEV-1".to_string())),
                )
                .conditions(vec![IncidentRuleCondition::new(
                    "severity".to_string(),
                    vec!["SEV-1".to_string(), "SEV-2".to_string()],
                )])
                .enabled(true)
                .task_payload("{}".to_string())
                .trigger(IncidentRuleTriggerType::INCIDENT_CREATED_TRIGGER),
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_incident_rule", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_rule(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
