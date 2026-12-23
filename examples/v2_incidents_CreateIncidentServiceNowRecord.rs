// Create an incident ServiceNow record returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentServiceNowRecordDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentServiceNowRecordDataRequest;
use datadog_api_client::datadogV2::model::IncidentServiceNowRecordPromptType;
use datadog_api_client::datadogV2::model::IncidentServiceNowRecordRequest;

#[tokio::main]
async fn main() {
    let body = IncidentServiceNowRecordRequest::new(IncidentServiceNowRecordDataRequest::new(
        IncidentServiceNowRecordDataAttributesRequest::new(
            "IT Support".to_string(),
            "my-service".to_string(),
            "my-instance".to_string(),
        )
        .record_id("abc123def456".to_string()),
        IncidentServiceNowRecordPromptType::INCIDENT_SERVICENOW_RECORD_PROMPT,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_incident_service_now_record", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .create_incident_service_now_record("incident_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
