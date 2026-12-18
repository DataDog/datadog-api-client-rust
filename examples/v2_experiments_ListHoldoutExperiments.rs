// List holdout experiments returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client::datadogV2::api_experiments::ListHoldoutExperimentsOptionalParams;

#[tokio::main]
async fn main() {
    // there is a valid "holdout" in the system
    let holdout_data_id =
        uuid::Uuid::parse_str(&std::env::var("HOLDOUT_DATA_ID").unwrap()).expect("Invalid UUID");
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api
        .list_holdout_experiments(
            holdout_data_id.clone(),
            ListHoldoutExperimentsOptionalParams::default(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
