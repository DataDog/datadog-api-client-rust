// Create an event pipeline returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_event_pipelines::EventPipelinesAPI;
use datadog_api_client::datadogV2::model::EventPipelineCreateAttributes;
use datadog_api_client::datadogV2::model::EventPipelineCreateData;
use datadog_api_client::datadogV2::model::EventPipelineCreateRequest;
use datadog_api_client::datadogV2::model::EventPipelineFilter;
use datadog_api_client::datadogV2::model::EventPipelineProcessor;
use datadog_api_client::datadogV2::model::EventPipelineStatusRemapper;
use datadog_api_client::datadogV2::model::EventPipelineStatusRemapperType;
use datadog_api_client::datadogV2::model::EventPipelineType;

#[tokio::main]
async fn main() {
    let body = EventPipelineCreateRequest::new(EventPipelineCreateData::new(
        EventPipelineCreateAttributes::new("Example-Event-Pipeline".to_string())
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
        EventPipelineType::EVENT_PIPELINE,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_event_pipeline", true);
    let api = EventPipelinesAPI::with_config(configuration);
    let resp = api.create_event_pipeline(body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
