// Update the event pipeline order returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_event_pipelines::EventPipelinesAPI;
use datadog_api_client::datadogV2::model::EventPipelineOrderAttributes;
use datadog_api_client::datadogV2::model::EventPipelineOrderType;
use datadog_api_client::datadogV2::model::EventPipelineOrderUpdateData;
use datadog_api_client::datadogV2::model::EventPipelineOrderUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "event_pipeline_order" in the system
    let event_pipeline_order_attributes_pipeline_ids_0 =
        std::env::var("EVENT_PIPELINE_ORDER_ATTRIBUTES_PIPELINE_IDS_0").unwrap();
    let body = EventPipelineOrderUpdateRequest::new(EventPipelineOrderUpdateData::new(
        EventPipelineOrderAttributes::new(vec![
            event_pipeline_order_attributes_pipeline_ids_0.clone()
        ]),
        EventPipelineOrderType::EVENT_PIPELINE_ORDER,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_event_pipeline_order", true);
    let api = EventPipelinesAPI::with_config(configuration);
    let resp = api.update_event_pipeline_order(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
