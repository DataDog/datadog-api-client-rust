// Aggregate cases returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_case_management::AggregateCasesOptionalParams;
use datadog_api_client::datadogV2::api_case_management::CaseManagementAPI;
use datadog_api_client::datadogV2::model::CaseAggregateGroupBy;
use datadog_api_client::datadogV2::model::CaseAggregateRequest;
use datadog_api_client::datadogV2::model::CaseAggregateRequestAttributes;
use datadog_api_client::datadogV2::model::CaseAggregateRequestData;
use datadog_api_client::datadogV2::model::CaseAggregateResourceType;

#[tokio::main]
async fn main() {
    let body = CaseAggregateRequest::new(CaseAggregateRequestData::new(
        CaseAggregateRequestAttributes::new(
            CaseAggregateGroupBy::new(vec!["status".to_string()], 14),
            "status:OPEN".to_string(),
        ),
        CaseAggregateResourceType::AGGREGATE,
    ));
    let configuration = datadog::Configuration::new();
    let api = CaseManagementAPI::with_config(configuration);
    let resp = api
        .aggregate_cases(
            body,
            AggregateCasesOptionalParams::default()
                .from(1636625471000)
                .to(1636629071000),
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
