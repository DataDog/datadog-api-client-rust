# Incident Response

`datadog-api-client-incident-response`

## Description

Incidents and their configuration, On-Call schedules, escalation policies, routing rules and paging.

Manage incident response, as well as associated attachments, metadata, and todos. See the [Incident Management page](https://docs.datadoghq.com/service_management/incident_management/) for more information.

Configure your [Datadog On-Call](https://docs.datadoghq.com/service_management/on-call/)
directly through the Datadog API.

Trigger and manage [Datadog On-Call](https://docs.datadoghq.com/service_management/on-call/)
pages directly through the Datadog API.

**Note**: On-Call Paging endpoints use a dedicated On-Call host for each Datadog site, not your organization's custom subdomain or the `api.` domain. Send all On-Call Paging requests, including requests to create a page, to the On-Call host for your site, such as `navy.oncall.datadoghq.com` for US1. The endpoint URLs on this page show the host for the site you select.

The host only determines which Datadog site receives the request. Your access token determines which organization the request applies to.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-incident-response
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_incident_response::datadogV2::api_incidents::IncidentsAPI;
use datadog_api_client_incident_response::datadogV2::api_incidents::ListIncidentsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_incidents", true);
    let api = IncidentsAPI::with_config(configuration);
    let resp = api.list_incidents(ListIncidentsOptionalParams::default()).await;
    if let Ok(value) = resp {
        println!("{:#?}", value);
    } else {
        println!("{:#?}", resp.unwrap_err());
    }
}
```

See the README of `datadog-api-client-core` for authentication, servers, unstable operations, proxies and retries.

## Author

support@datadoghq.com
