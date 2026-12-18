// Detach a holdout from an experiment returns "The holdout was detached." response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;

#[tokio::main]
async fn main() {
    // there is a valid "configured_experiment" in the system
    let configured_experiment_data_id =
        uuid::Uuid::parse_str(&std::env::var("CONFIGURED_EXPERIMENT_DATA_ID").unwrap())
            .expect("Invalid UUID");

    // there is a valid "holdout_with_experiment" in the system
    let holdout_with_experiment_data_id =
        uuid::Uuid::parse_str(&std::env::var("HOLDOUT_WITH_EXPERIMENT_DATA_ID").unwrap())
            .expect("Invalid UUID");
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api
        .detach_experiment_holdout(
            configured_experiment_data_id.clone(),
            holdout_with_experiment_data_id.clone(),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
