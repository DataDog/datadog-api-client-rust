// Update experiment holdout evaluation order returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client::datadogV2::model::ExperimentsExperimentHoldoutOrderV2DTODataType;
use datadog_api_client::datadogV2::model::ExperimentsUpdateExperimentHoldoutOrderV2Request;
use datadog_api_client::datadogV2::model::ExperimentsUpdateExperimentHoldoutOrderV2RequestData;
use datadog_api_client::datadogV2::model::ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes;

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
    let body = ExperimentsUpdateExperimentHoldoutOrderV2Request::new(
        ExperimentsUpdateExperimentHoldoutOrderV2RequestData::new(
            ExperimentsUpdateExperimentHoldoutOrderV2RequestDataAttributes::new(vec![
                holdout_with_experiment_data_id.clone(),
            ]),
            ExperimentsExperimentHoldoutOrderV2DTODataType::EXPERIMENT_HOLDOUT_ORDERS,
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api
        .update_experiment_holdout_order(configured_experiment_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
