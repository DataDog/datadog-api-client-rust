// Update a project with pinned Jira integration template returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_case_management::CaseManagementAPI;
use datadog_api_client::datadogV2::model::IntegrationJira;
use datadog_api_client::datadogV2::model::IntegrationJiraInboundCreation;
use datadog_api_client::datadogV2::model::ProjectResourceType;
use datadog_api_client::datadogV2::model::ProjectSettings;
use datadog_api_client::datadogV2::model::ProjectUpdate;
use datadog_api_client::datadogV2::model::ProjectUpdateAttributes;
use datadog_api_client::datadogV2::model::ProjectUpdateRequest;

#[tokio::main]
async fn main() {
    let body = ProjectUpdateRequest::new(
        ProjectUpdate::new(ProjectResourceType::PROJECT).attributes(
            ProjectUpdateAttributes::new().settings(
                ProjectSettings::new().integration_jira(
                    IntegrationJira::new()
                        .inbound_creation(
                            IntegrationJiraInboundCreation::new()
                                .enabled(true)
                                .work_type_id("00000000-0000-0000-0000-000000000001".to_string()),
                        )
                        .template_id("8c6a4d6e-3f2b-4c1a-9e7d-2b5f0a1c9d84".to_string()),
                ),
            ),
        ),
    );
    let configuration = datadog::Configuration::new();
    let api = CaseManagementAPI::with_config(configuration);
    let resp = api.update_project("project_id".to_string(), body).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
