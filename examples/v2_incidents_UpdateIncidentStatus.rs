// Update an incident status returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::api_incidents::UpdateIncidentStatusOptionalParams;
use datadog_api_client::datadogV2::model::IncidentStatusColor;
use datadog_api_client::datadogV2::model::IncidentStatusPatchDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentStatusPatchDataRequest;
use datadog_api_client::datadogV2::model::IncidentStatusPatchRequest;
use datadog_api_client::datadogV2::model::IncidentStatusType;

#[tokio::main]
async fn main() {
    // there is a valid "incident_status" in the system
    let incident_status_data_id =
        uuid::Uuid::parse_str(&std::env::var("INCIDENT_STATUS_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let body = IncidentStatusPatchRequest::new(
        IncidentStatusPatchDataRequest::new(
            incident_status_data_id.clone(),
            IncidentStatusType::INCIDENT_STATUSES,
        )
        .attributes(
            IncidentStatusPatchDataAttributesRequest::new()
                .color(IncidentStatusColor::ORANGE)
                .description(Some(
                    "The team is investigating the cause of the incident.".to_string(),
                ))
                .enabled(true)
                .ordinal("1.5".to_string()),
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_incident_status", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_status(
            incident_status_data_id.clone(),
            body,
            UpdateIncidentStatusOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
