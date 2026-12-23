// Update an incident configuration returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentConfigurationPatchDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentConfigurationPatchDataRequest;
use datadog_api_client::datadogV2::model::IncidentConfigurationPatchRequest;
use datadog_api_client::datadogV2::model::IncidentConfigurationType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentConfigurationPatchRequest::new(
        IncidentConfigurationPatchDataRequest::new(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            IncidentConfigurationType::INCIDENTS_CONFIGURATIONS,
        )
        .attributes(
            IncidentConfigurationPatchDataAttributesRequest::new()
                .execute_integrations(true)
                .execute_notification_rules(true)
                .include_in_analytics(true)
                .include_in_search(true),
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_incident_configuration", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_configuration("incident_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
