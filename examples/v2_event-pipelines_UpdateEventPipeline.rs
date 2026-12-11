// Update an event pipeline returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_event_pipelines::EventPipelinesAPI;
use datadog_api_client::datadogV2::model::EventPipelineFilter;
use datadog_api_client::datadogV2::model::EventPipelineProcessor;
use datadog_api_client::datadogV2::model::EventPipelineStatusRemapper;
use datadog_api_client::datadogV2::model::EventPipelineStatusRemapperType;
use datadog_api_client::datadogV2::model::EventPipelineType;
use datadog_api_client::datadogV2::model::EventPipelineUpdateAttributes;
use datadog_api_client::datadogV2::model::EventPipelineUpdateData;
use datadog_api_client::datadogV2::model::EventPipelineUpdateRequest;

#[tokio::main]
async fn main() {
    // there is a valid "event_pipeline" in the system
    let event_pipeline_data_id = std::env::var("EVENT_PIPELINE_DATA_ID").unwrap();
    let body = EventPipelineUpdateRequest::new(EventPipelineUpdateData::new(
        EventPipelineUpdateAttributes::new("Example-Event-Pipeline-updated".to_string())
            .filter(EventPipelineFilter::new().query("source:datadog-api-client-test".to_string()))
            .is_enabled(false)
            .processors(vec![EventPipelineProcessor::EventPipelineStatusRemapper(
                Box::new(
                    EventPipelineStatusRemapper::new(
                        vec!["state".to_string()],
                        EventPipelineStatusRemapperType::STATUS_REMAPPER,
                    )
                    .is_enabled(true)
                    .name("Remap status".to_string()),
                ),
            )]),
        event_pipeline_data_id.clone(),
        EventPipelineType::EVENT_PIPELINE,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_event_pipeline", true);
    let api = EventPipelinesAPI::with_config(configuration);
    let resp = api
        .update_event_pipeline(event_pipeline_data_id.clone(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
