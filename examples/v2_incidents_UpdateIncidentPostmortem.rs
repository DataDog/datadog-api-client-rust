// Update incident postmortem returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::api_incidents::UpdateIncidentPostmortemOptionalParams;
use datadog_api_client::datadogV2::model::IncidentPostmortemStatus;
use datadog_api_client::datadogV2::model::IncidentPostmortemType;
use datadog_api_client::datadogV2::model::IncidentPostmortemUpdateAttributes;
use datadog_api_client::datadogV2::model::IncidentPostmortemUpdateData;
use datadog_api_client::datadogV2::model::IncidentPostmortemUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "incident" in the system
    let incident_data_id = std::env::var("INCIDENT_DATA_ID").unwrap();

    // there is a valid "incident_postmortem" in the system
    let incident_postmortem_data_id = std::env::var("INCIDENT_POSTMORTEM_DATA_ID").unwrap();
    let body = IncidentPostmortemUpdateRequest::new(
        IncidentPostmortemUpdateData::new(
            IncidentPostmortemUpdateAttributes::new().status(IncidentPostmortemStatus::COMPLETED),
            IncidentPostmortemType::INCIDENT_POSTMORTEMS,
        )
        .id(incident_postmortem_data_id.clone()),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_incident_postmortem", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_postmortem(
            incident_data_id.clone(),
            body,
            UpdateIncidentPostmortemOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
