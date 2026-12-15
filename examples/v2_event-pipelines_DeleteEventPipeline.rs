// Delete an event pipeline returns "No Content" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_event_pipelines::EventPipelinesAPI;

#[tokio::main]
async fn main() {
    // there is a valid "event_pipeline" in the system
    let event_pipeline_data_id = std::env::var("EVENT_PIPELINE_DATA_ID").unwrap();
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.delete_event_pipeline", true);
    let api = EventPipelinesAPI::with_config(configuration);
    let resp = api
        .delete_event_pipeline(event_pipeline_data_id.clone())
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
