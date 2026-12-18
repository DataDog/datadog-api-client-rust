// Get a holdout returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client::datadogV2::api_experiments::GetHoldoutOptionalParams;
use datadog_api_client::datadogV2::model::ExperimentsHoldoutInclude;

#[tokio::main]
async fn main() {
    // there is a valid "holdout" in the system
    let holdout_data_id =
        uuid::Uuid::parse_str(&std::env::var("HOLDOUT_DATA_ID").unwrap()).expect("Invalid UUID");
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api
        .get_holdout(
            holdout_data_id.clone(),
            GetHoldoutOptionalParams::default().include(ExperimentsHoldoutInclude::CONFIGURATION),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
