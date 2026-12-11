# Fleet Automation

`datadog-api-client-fleet-automation`

## Description

Agent configuration and upgrade deployments, schedules and Agent health issues.

List open Agent Health issues across your organization and get an issue with its available remediation. Issues are reported by node Agents, Cluster Agents, and OpenTelemetry collectors. The meaning of `resource_id` depends on `resource_kind`: hostname for `host`, DaemonSet UID for `deployment` (node Agent), cluster UUID for `cluster`, hostname of the host running the Cluster Agent for `cluster_agent`, or OpenTelemetry collector ID for `otel`.

Manage automated deployments across your fleet of hosts.

Fleet Automation provides two types of deployments:

Configuration Deployments (`/configure`):
- Apply configuration file changes to target hosts
- Support merge-patch operations to update specific configuration fields
- Support delete operations to remove configuration files
- Useful for updating Datadog Agent settings, integration configs, and more

Package Upgrade Deployments (`/upgrade`):
- Upgrade the Datadog Agent to specific versions

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-fleet-automation
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_fleet_automation::datadogV2::api_agent_health::AgentHealthAPI;
use datadog_api_client_fleet_automation::datadogV2::api_agent_health::ListAgentHealthHostIssuesOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = AgentHealthAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.list_agent_health_host_issues(resource_id, ListAgentHealthHostIssuesOptionalParams::default()).await;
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
