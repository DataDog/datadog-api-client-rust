// List metric SQL model property values returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api
        .list_metric_sql_model_property_values(
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440020").expect("invalid UUID"),
            Uuid::parse_str("550e8400-e29b-41d4-a716-446655440023").expect("invalid UUID"),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
