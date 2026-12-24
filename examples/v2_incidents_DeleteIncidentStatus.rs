// Delete an incident status returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;

#[tokio::main]
async fn main() {
    // there is a valid "incident_status" in the system
    let incident_status_data_id =
        uuid::Uuid::parse_str(&std::env::var("INCIDENT_STATUS_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_incident_status", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .delete_incident_status(incident_status_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
