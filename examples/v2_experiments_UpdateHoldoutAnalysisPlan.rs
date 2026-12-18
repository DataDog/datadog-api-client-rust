// Update holdout analysis plan returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_experiments::ExperimentsAPI;
use datadog_api_client::datadogV2::model::ExperimentsAnalysisPlanWriteV2RequestDataType;
use datadog_api_client::datadogV2::model::ExperimentsHoldoutAnalysisPlanV2Attributes;
use datadog_api_client::datadogV2::model::ExperimentsHoldoutAnalysisPlanV2Request;
use datadog_api_client::datadogV2::model::ExperimentsHoldoutAnalysisPlanV2RequestData;

#[tokio::main]
async fn main() {
    // there is a valid "holdout" in the system
    let holdout_data_id =
        uuid::Uuid::parse_str(&std::env::var("HOLDOUT_DATA_ID").unwrap()).expect("Invalid UUID");
    let body = ExperimentsHoldoutAnalysisPlanV2Request::new(
        ExperimentsHoldoutAnalysisPlanV2RequestData::new(
            ExperimentsHoldoutAnalysisPlanV2Attributes::new()
                .confidence_level(0.9 as f64)
                .is_cuped_enabled(true),
            holdout_data_id.clone(),
            ExperimentsAnalysisPlanWriteV2RequestDataType::ANALYSIS_PLANS,
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = ExperimentsAPI::with_config(configuration);
    let resp = api
        .update_holdout_analysis_plan(holdout_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
