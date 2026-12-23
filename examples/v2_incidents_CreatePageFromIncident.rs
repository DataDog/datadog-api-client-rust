// Create a page from an incident returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentCreatePageFromIncidentDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentCreatePageFromIncidentDataRequest;
use datadog_api_client::datadogV2::model::IncidentCreatePageFromIncidentRequest;
use datadog_api_client::datadogV2::model::IncidentCreatePageFromIncidentType;
use datadog_api_client::datadogV2::model::IncidentPageRoleReference;
use datadog_api_client::datadogV2::model::IncidentPageRoleType;
use datadog_api_client::datadogV2::model::IncidentPageTarget;
use datadog_api_client::datadogV2::model::IncidentPageTargetType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body =
        IncidentCreatePageFromIncidentRequest::new(IncidentCreatePageFromIncidentDataRequest::new(
            IncidentCreatePageFromIncidentDataAttributesRequest::new()
                .description("A critical incident affecting production systems.".to_string())
                .incident_public_id("12345".to_string())
                .role(IncidentPageRoleReference::new(
                    Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
                    IncidentPageRoleType::INCIDENT_USER_DEFINED_ROLES,
                ))
                .services(vec!["web-store".to_string(), "checkout".to_string()])
                .tags(vec!["env:prod".to_string()])
                .target(IncidentPageTarget::new(
                    "my-team-handle".to_string(),
                    IncidentPageTargetType::TEAM_UUID,
                ))
                .title("Production outage - SEV-1".to_string()),
            IncidentCreatePageFromIncidentType::PAGE,
        ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_page_from_incident", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .create_page_from_incident("incident_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
