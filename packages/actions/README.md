# Actions and Remediations

`datadog-api-client-actions`

## Description

App Builder apps, workflows and their instances, action connections, datastores, forms and execution policies.

Action connections extend your installed integrations and allow you to take action in your third-party systems
(e.g. AWS, GitLab, and Statuspage) with Datadog’s Workflow Automation and App Builder products.

Datadog’s Integrations automatically provide authentication for Slack, Microsoft Teams, PagerDuty, Opsgenie,
JIRA, GitHub, and Statuspage. You do not need additional connections in order to access these tools within
Workflow Automation and App Builder.

To authenticate with your own GitHub App or personal access token, create a GitHub connection.

We offer granular access control for editing and resolving connections.

Leverage the Actions Datastore API to create, modify, and delete
items in datastores owned by your organization.

Datadog App Builder provides a low-code solution to rapidly develop and integrate secure, customized applications into your monitoring stack that are built to accelerate remediation at scale. These API endpoints allow you to create, read, update, delete, and publish apps.

Execution policies control which actions Datadog Action Platform is allowed to run
and where. Each policy pairs an effect (allow or deny) with a pattern of actions,
and can scope that decision to specific resources.

The Datadog Forms API lets you create and manage forms within the App Builder platform.
You can configure form settings, manage versions, and publish forms.

Datadog Workflow Automation allows you to automate your end-to-end processes by connecting Datadog with the rest of your tech stack. Build workflows to auto-remediate your alerts, streamline your incident and security processes, and reduce manual toil. Workflow Automation supports over 1,000+ OOTB actions, including AWS, JIRA, ServiceNow, GitHub, and OpenAI. Learn more in our Workflow Automation docs [here](https://docs.datadoghq.com/service_management/workflows/).

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-actions
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_actions::datadogV2::api_action_connection::ActionConnectionAPI;
use datadog_api_client_actions::datadogV2::api_action_connection::ListAppKeyRegistrationsOptionalParams;

#[tokio::main]
async fn main() {
    let configuration = datadog::Configuration::new();
    let api = ActionConnectionAPI::with_config(configuration);
    let resp = api.list_app_key_registrations(ListAppKeyRegistrationsOptionalParams::default()).await;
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
