// Create an incident status returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::CreateIncidentStatusOptionalParams;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentStatusCategory;
use datadog_api_client::datadogV2::model::IncidentStatusColor;
use datadog_api_client::datadogV2::model::IncidentStatusDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentStatusDataRequest;
use datadog_api_client::datadogV2::model::IncidentStatusIncidentTypeRelationship;
use datadog_api_client::datadogV2::model::IncidentStatusIncidentTypeRelationshipData;
use datadog_api_client::datadogV2::model::IncidentStatusRelationshipsRequest;
use datadog_api_client::datadogV2::model::IncidentStatusRequest;
use datadog_api_client::datadogV2::model::IncidentStatusType;
use datadog_api_client::datadogV2::model::IncidentTypeType;

#[tokio::main]
async fn main() {
    // there is a valid "incident_type" in the system
    let incident_type_data_id = std::env::var("INCIDENT_TYPE_DATA_ID").unwrap();
    let body = IncidentStatusRequest::new(IncidentStatusDataRequest::new(
        IncidentStatusDataAttributesRequest::new(
            IncidentStatusCategory::LIVE,
            IncidentStatusColor::RED,
            "Example-Incident".to_string(),
        )
        .description(Some(
            "The team is investigating the cause of the incident.".to_string(),
        ))
        .enabled(true)
        .is_default(false),
        IncidentStatusRelationshipsRequest::new(IncidentStatusIncidentTypeRelationship::new(
            IncidentStatusIncidentTypeRelationshipData::new(
                incident_type_data_id.clone(),
                IncidentTypeType::INCIDENT_TYPES,
            ),
        )),
        IncidentStatusType::INCIDENT_STATUSES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_incident_status", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .create_incident_status(body, CreateIncidentStatusOptionalParams::default())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
