# Device Monitoring

`datadog-api-client-device-monitoring`

## Description

End-user devices reported by the Datadog Agent, with their health, hardware and connectivity attributes.

Inspect devices reported by the Datadog Agent on end-user laptops, desktops,
and mobile devices, including their health, hardware, and connectivity attributes.

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-device-monitoring
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_device_monitoring::datadogV2::api_end_user_device_monitoring::EndUserDeviceMonitoringAPI;
use datadog_api_client_device_monitoring::datadogV2::api_end_user_device_monitoring::GetEUDMDevicesOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.get_eudm_devices", true);
    let api = EndUserDeviceMonitoringAPI::with_config(configuration);
    let resp = api.get_eudm_devices(GetEUDMDevicesOptionalParams::default()).await;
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
