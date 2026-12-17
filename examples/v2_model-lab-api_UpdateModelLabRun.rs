// Update a Model Lab run returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_model_lab_api::ModelLabAPIAPI;
use datadog_api_client::datadogV2::model::ModelLabRunType;
use datadog_api_client::datadogV2::model::ModelLabRunUpdateDataAttributesRequest;
use datadog_api_client::datadogV2::model::ModelLabRunUpdateDataRequest;
use datadog_api_client::datadogV2::model::ModelLabRunUpdateRequest;

#[tokio::main]
async fn main() {
    let body = ModelLabRunUpdateRequest::new(ModelLabRunUpdateDataRequest::new(
        ModelLabRunUpdateDataAttributesRequest::new("llama-8b sweep 3".to_string()),
        "42".to_string(),
        ModelLabRunType::RUNS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_model_lab_run", true);
    let api = ModelLabAPIAPI::with_config(configuration);
    let resp = api.update_model_lab_run(42, body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
