// Get a pipeline preserves opaque UI metadata
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_observability_pipelines::ObservabilityPipelinesAPI;

#[tokio::main]
async fn main() {
    // there is a valid "pipeline_with_ui_metadata" in the system
    let pipeline_with_ui_metadata_data_id =
        std::env::var("PIPELINE_WITH_UI_METADATA_DATA_ID").unwrap();
    let configuration = datadog::Configuration::new();
    let api = ObservabilityPipelinesAPI::with_config(configuration);
    let resp = api
        .get_pipeline(pipeline_with_ui_metadata_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
