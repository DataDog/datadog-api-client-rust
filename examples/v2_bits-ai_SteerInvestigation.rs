// Steer a Bits AI investigation returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_ai::BitsAIAPI;
use datadog_api_client::datadogV2::model::SteerInvestigationRequest;
use datadog_api_client::datadogV2::model::SteerInvestigationRequestData;
use datadog_api_client::datadogV2::model::SteerInvestigationRequestDataAttributes;
use datadog_api_client::datadogV2::model::SteerInvestigationRequestType;

#[tokio::main]
async fn main() {
    let body = SteerInvestigationRequest::new(SteerInvestigationRequestData::new(
        SteerInvestigationRequestDataAttributes::new("Focus on the checkout service.".to_string()),
        SteerInvestigationRequestType::STEER_INVESTIGATION_REQUEST,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.steer_investigation", true);
    let api = BitsAIAPI::with_config(configuration);
    let resp = api.steer_investigation("id".to_string(), body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
