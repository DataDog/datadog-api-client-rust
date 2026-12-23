// Update an incident Google Chat configuration returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationPatchDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationPatchDataRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationPatchRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleChatConfigurationType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentGoogleChatConfigurationPatchRequest::new(
        IncidentGoogleChatConfigurationPatchDataRequest::new(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            IncidentGoogleChatConfigurationType::GOOGLE_CHAT_CONFIGURATIONS,
        )
        .attributes(
            IncidentGoogleChatConfigurationPatchDataAttributesRequest::new()
                .domain_id("my-domain".to_string())
                .space_name_template("{{incident.title}}".to_string())
                .space_target_audience_id("123456789".to_string())
                .space_time_zone("America/New_York".to_string()),
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_incident_google_chat_configuration", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_google_chat_configuration(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            body,
        )
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
