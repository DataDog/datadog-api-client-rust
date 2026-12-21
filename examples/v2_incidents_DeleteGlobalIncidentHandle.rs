// Delete global incident handle returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_global_incident_handle", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .delete_global_incident_handle(
            Uuid::parse_str("b2494081-cdf0-4205-b366-4e1dd4fdf0bf").expect("invalid UUID"),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
