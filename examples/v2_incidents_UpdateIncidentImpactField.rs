// Update an incident impact field returns "OK" response
use datadog_api_client::datadog;
use datadog_api_client::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client::datadogV2::model::IncidentImpactFieldChoice;
use datadog_api_client::datadogV2::model::IncidentImpactFieldDataAttributesRequest;
use datadog_api_client::datadogV2::model::IncidentImpactFieldDataRequest;
use datadog_api_client::datadogV2::model::IncidentImpactFieldRelationshipsRequest;
use datadog_api_client::datadogV2::model::IncidentImpactFieldRequest;
use datadog_api_client::datadogV2::model::IncidentImpactFieldType;
use datadog_api_client::datadogV2::model::IncidentImpactFieldValueType;
use datadog_api_client::datadogV2::model::IncidentTypeType;
use datadog_api_client::datadogV2::model::RelationshipToIncidentType;
use datadog_api_client::datadogV2::model::RelationshipToIncidentTypeData;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let body = IncidentImpactFieldRequest::new(IncidentImpactFieldDataRequest::new(
        IncidentImpactFieldDataAttributesRequest::new(
            "Customer Impact Scope".to_string(),
            IncidentImpactFieldValueType::DROPDOWN,
            "customer_impact_scope".to_string(),
        )
        .field_choices(vec![IncidentImpactFieldChoice::new(
            "Critical".to_string(),
            "critical".to_string(),
        )
        .description("Affects all customers".to_string())])
        .tag_key(Some("env".to_string())),
        IncidentImpactFieldRelationshipsRequest::new(RelationshipToIncidentType::new(
            RelationshipToIncidentTypeData::new(
                "00000000-0000-0000-0000-000000000000".to_string(),
                IncidentTypeType::INCIDENT_TYPES,
            ),
        )),
        IncidentImpactFieldType::IMPACT_FIELDS,
    ));
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.update_incident_impact_field", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api
        .update_incident_impact_field(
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
