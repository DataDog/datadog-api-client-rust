# Usage and Billing

`datadog-api-client-usage-metering`

## Description

Usage metering, cost attribution, seat assignment and the product SKU catalog.

Look up the Datadog SKUs that are generally available, together with the public list
prices, allotments, and tiered pricing that apply to them on a given date.

The seats API allows you to view, assign, and unassign seats for your organization.

The usage metering API allows you to get hourly, daily, and
monthly usage across multiple facets of Datadog.
This API is available to all Pro and Enterprise customers.

**Note**: Usage data is delayed by up to 72 hours from when it was incurred.
It is retained for 15 months.

You can retrieve up to 24 hours of hourly usage data for multiple organizations,
and up to two months of hourly usage data for a single organization in one request.
Learn more on the [usage details documentation](https://docs.datadoghq.com/account_management/billing/usage_details/).

## Installation

```sh
cargo add datadog-api-client-core datadog-api-client-usage-metering
```

## Getting Started

```rust,ignore
use datadog_api_client_core::datadog;
use datadog_api_client_usage_metering::datadogV2::api_product_catalog::ProductCatalogAPI;
use datadog_api_client_usage_metering::datadogV2::api_product_catalog::ListProductCatalogSKUsOptionalParams;

#[tokio::main]
async fn main() {
    let mut configuration = datadog::Configuration::new();
    configuration.set_unstable_operation_enabled("v2.list_product_catalog_sk_us", true);
    let api = ProductCatalogAPI::with_config(configuration);
    // Define the arguments of the call first.
    let resp = api.list_product_catalog_sk_us(version, ListProductCatalogSKUsOptionalParams::default()).await;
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
