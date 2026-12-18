// Attach a holdout to an experiment returns "The holdout was attached." response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client::datadogV2::model::ExperimentsAttachExperimentHoldoutV2Request;
use datadog_api_client::datadogV2::model::ExperimentsAttachExperimentHoldoutV2RequestData;
use datadog_api_client::datadogV2::model::ExperimentsExperimentHoldoutV2DTODataType;

#[tokio::main]
async fn main() {
    // there is a valid "configured_experiment" in the system
    let configured_experiment_data_id =
        uuid::Uuid::parse_str(&std::env::var("CONFIGURED_EXPERIMENT_DATA_ID").unwrap())
            .expect("Invalid UUID");

    // there is a valid "holdout" in the system
    let holdout_data_id =
        uuid::Uuid::parse_str(&std::env::var("HOLDOUT_DATA_ID").unwrap()).expect("Invalid UUID");
    let body = ExperimentsAttachExperimentHoldoutV2Request::new(
        ExperimentsAttachExperimentHoldoutV2RequestData::new(
            holdout_data_id.clone(),
            ExperimentsExperimentHoldoutV2DTODataType::EXPERIMENT_HOLDOUTS,
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api
        .attach_experiment_holdout(configured_experiment_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
