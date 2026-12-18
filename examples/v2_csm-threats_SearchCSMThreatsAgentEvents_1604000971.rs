// Search Workload Protection agent events returns "OK" response with pagination
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_csm_threats::CSMThreatsAPI;
use datadog_api_client::datadogV2::api_csm_threats::SearchCSMThreatsAgentEventsOptionalParams;
use datadog_api_client::datadogV2::model::CSMThreatsAgentEventsQueryFilter;
use datadog_api_client::datadogV2::model::CSMThreatsAgentEventsQueryOptions;
use datadog_api_client::datadogV2::model::CSMThreatsAgentEventsQueryPageOptions;
use datadog_api_client::datadogV2::model::CSMThreatsAgentEventsSearchRequest;
use datadog_api_client::datadogV2::model::CSMThreatsAgentEventsSort;
use futures_util::pin_mut;
use futures_util::stream::StreamExt;

#[tokio::main]
async fn main() {
    let body =
        CSMThreatsAgentEventsSearchRequest::new()
            .filter(
                CSMThreatsAgentEventsQueryFilter::new()
                    .from("now-15m".to_string())
                    .include_internal_events(false)
                    .query("@evt.name:exec".to_string())
                    .to("now".to_string()),
            )
            .options(CSMThreatsAgentEventsQueryOptions::new().time_offset(3600))
            .page(
                CSMThreatsAgentEventsQueryPageOptions::new()
                    .cursor(
                        "eyJzdGFydEF0IjoiQVFBQUFYS2tMS3pPbm40NGV3QUFBQUJCV0V0clRFdDZVbG8zY3pCRmNsbHJiVmxDWlEifQ==".to_string(),
                    )
                    .limit(25),
            )
            .sort(CSMThreatsAgentEventsSort::TIMESTAMP_ASCENDING);
    let configuration = datadog::Configuration::new();
    let api = CSMThreatsAPI::with_config(configuration);
    let response = api.search_csm_threats_agent_events_with_pagination(
        SearchCSMThreatsAgentEventsOptionalParams::default().body(body),
    );
    pin_mut!(response);
    while let Some(resp) = response.next().await {
        if let Ok(value) = resp {
            println!("{:#?}", value);
        } else {
            println!("{:#?}", resp.unwrap_err());
        }
    }
}
