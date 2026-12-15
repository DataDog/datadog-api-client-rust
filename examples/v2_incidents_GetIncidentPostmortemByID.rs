// Get incident postmortem by ID returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::GetIncidentPostmortemByIDOptionalParams;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;

#[tokio::main]
async fn main() {
    // there is a valid "incident_postmortem" in the system
    let incident_postmortem_data_id = std::env::var("INCIDENT_POSTMORTEM_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_incident_postmortem_by_id", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .get_incident_postmortem_by_id(
            incident_postmortem_data_id.clone(),
            GetIncidentPostmortemByIDOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
