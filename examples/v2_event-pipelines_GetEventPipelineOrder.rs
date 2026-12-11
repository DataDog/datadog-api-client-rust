// Get the event pipeline order returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_event_pipelines::EventPipelinesAPI;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_event_pipeline_order", true);
    let api = EventPipelinesAPI::with_config(configuration);
    let resp = api.get_event_pipeline_order().await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
