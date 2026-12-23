// Create an incident timestamp override returns "Created" response
use chrono::{DateTime, Utc};
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentTimestampOverrideDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentTimestampOverrideDataRequest;
use datadog_api_client::datadogV2::model::IncidentTimestampOverrideRequest;
use datadog_api_client::datadogV2::model::IncidentTimestampOverrideType;
use datadog_api_client::datadogV2::model::IncidentTimestampType;

#[tokio::main]
async fn main() {
    let body = IncidentTimestampOverrideRequest::new(IncidentTimestampOverrideDataRequest::new(
        IncidentTimestampOverrideDataAttributesRequest::new(
            IncidentTimestampType::DETECTED,
            DateTime::parse_from_rfc3339("2024-01-01T10:00:00+00:00")
                .expect("Failed to parse datetime")
                .with_timezone(&Utc),
        ),
        IncidentTimestampOverrideType::INCIDENTS_TIMESTAMP_OVERRIDES,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.create_timestamp_override", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .create_timestamp_override("incident_id".to_string(), body)
        .await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
