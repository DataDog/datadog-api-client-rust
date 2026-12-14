// Resume a Bits AI investigation returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_bits_ai::BitsAIAPI;
use datadog_api_client::datadogV2::model::ResumeInvestigationRequest;
use datadog_api_client::datadogV2::model::ResumeInvestigationRequestData;
use datadog_api_client::datadogV2::model::ResumeInvestigationRequestDataAttributes;
use datadog_api_client::datadogV2::model::ResumeInvestigationRequestType;

#[tokio::main]
async fn main() {
    let body = ResumeInvestigationRequest::new(ResumeInvestigationRequestData::new(
        ResumeInvestigationRequestDataAttributes::new("Check the deployment timeline.".to_string()),
        ResumeInvestigationRequestType::RESUME_INVESTIGATION_REQUEST,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.resume_investigation", true);
    let api = BitsAIAPI::with_config(configuration);
    let resp = api.resume_investigation("id".to_string(), body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
