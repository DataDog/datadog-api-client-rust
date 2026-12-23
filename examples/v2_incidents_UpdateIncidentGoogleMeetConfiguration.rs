// Update an incident Google Meet configuration returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationPatchDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationPatchDataRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationPatchRequest;
use datadog_api_client::datadogV2::model::IncidentGoogleMeetConfigurationType;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentGoogleMeetConfigurationPatchRequest::new(
        IncidentGoogleMeetConfigurationPatchDataRequest::new(
            Uuid::parse_str("00000000-0000-0000-0000-000000000000").expect("invalid UUID"),
            IncidentGoogleMeetConfigurationType::GOOGLE_MEET_CONFIGURATIONS,
        )
        .attributes(
            IncidentGoogleMeetConfigurationPatchDataAttributesRequest::new()
                .allow_manual_meeting_creation(true)
                .auto_summarize(false),
        ),
    );
    let mut configuration = datadog::Configuration::new();
    configuration
        .set_unstable_operation_enabled("v2.update_incident_google_meet_configuration", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_google_meet_configuration(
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
