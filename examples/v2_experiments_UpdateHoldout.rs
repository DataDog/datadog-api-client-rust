// Update a holdout returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client::datadogV2::model::ExperimentsHoldoutV2DTODataType;
use datadog_api_client::datadogV2::model::ExperimentsUpdateHoldoutV2Request;
use datadog_api_client::datadogV2::model::ExperimentsUpdateHoldoutV2RequestData;
use datadog_api_client::datadogV2::model::ExperimentsUpdateHoldoutV2RequestDataAttributes;

#[tokio::main]
async fn main() {
    // there is a valid "holdout" in the system
    let holdout_data_id =
        uuid::Uuid::parse_str(&std::env::var("HOLDOUT_DATA_ID").unwrap()).expect("Invalid UUID");
    let body = ExperimentsUpdateHoldoutV2Request::new(ExperimentsUpdateHoldoutV2RequestData::new(
        ExperimentsUpdateHoldoutV2RequestDataAttributes::new()
            .name("holdout-14bb9543f523edde-updated".to_string()),
        holdout_data_id.clone(),
        ExperimentsHoldoutV2DTODataType::HOLDOUTS,
    ));
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api.update_holdout(holdout_data_id.clone(), body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
