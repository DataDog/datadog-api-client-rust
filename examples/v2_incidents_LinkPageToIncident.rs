// Link a page to an incident returns "Created" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentOnCallPageDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentOnCallPageDataRequest;
use datadog_api_client::datadogV2::model::IncidentOnCallPageLinkRequest;
use datadog_api_client::datadogV2::model::IncidentOnCallPageTarget;
use datadog_api_client::datadogV2::model::IncidentOnCallPageType;

#[tokio::main]
async fn main() {
    let body = IncidentOnCallPageLinkRequest::new(
        IncidentOnCallPageDataRequest::new("PAGE-12345".to_string(), IncidentOnCallPageType::PAGE)
            .attributes(
                IncidentOnCallPageDataAttributesRequest::new()
                    .key("PAGE-12345".to_string())
                    .page_target(IncidentOnCallPageTarget::new(
                        "my-oncall-team".to_string(),
                        "team_handle".to_string(),
                    ))
                    .team_id("team-abc-123".to_string()),
            ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.link_page_to_incident", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .link_page_to_incident("incident_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
