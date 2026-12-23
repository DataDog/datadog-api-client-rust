// Create an incident configuration returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentConfigurationDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentConfigurationDataRequest;
use datadog_api_client::datadogV2::model::IncidentConfigurationRequest;
use datadog_api_client::datadogV2::model::IncidentConfigurationType;

#[tokio::main]
async fn main() {
    let body = IncidentConfigurationRequest::new(
        IncidentConfigurationDataRequest::new(IncidentConfigurationType::INCIDENTS_CONFIGURATIONS)
            .attributes(
                IncidentConfigurationDataAttributesRequest::new()
                    .execute_integrations(true)
                    .execute_notification_rules(true)
                    .include_in_analytics(true)
                    .include_in_search(true),
            ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_incident_configuration", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .create_incident_configuration("incident_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
