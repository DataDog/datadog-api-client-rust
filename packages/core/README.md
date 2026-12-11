# datadog-api-client-core

This crate is the runtime core of the Rust clients for the [Datadog API](https://docs.datadoghq.com/api/):
configuration, authentication, the HTTP client with retries, request compression, servers, errors and serialization
helpers. Each client package depends on it; add it together with the packages of the APIs you use.

## Installation

Run `cargo add datadog-api-client-core`.

## Configuration

Build one `Configuration` and pass it to the `with_config` constructor of any API in a client package:

```rust,ignore
use datadog_api_client_core::datadog;

let mut configuration = datadog::Configuration::new();
```

This `Configuration` is a different type from `datadog_api_client::datadog::Configuration` of the
`datadog-api-client` crate, so settings made on one don't reach calls through the other.

### Authentication

`Configuration::new()` reads the `DD_API_KEY` and `DD_APP_KEY` environment variables. To provide your own credentials,
set them on the configuration:

```rust,ignore
configuration.set_auth_key(
    "apiKeyAuth",
    datadog::APIKey {
        key: "<DD-API-KEY>".to_string(),
        prefix: "".to_owned(),
    },
);
```

### Datacenter Selection

The default site is `datadoghq.com`. Set `DD_SITE`, or the `site` server variable:

```rust,ignore
configuration.server_variables.insert("site".into(), "datadoghq.eu".into());
```

`server_operation_index` and `server_operation_variables` override the server of one operation, keyed
`<api_version>.<method_name>`. The default servers of operations that have their own live in their packages.

### Unstable Endpoints

Unstable endpoints are disabled until you enable them by API version and method name:

```rust,ignore
configuration.set_unstable_operation_enabled("<api_version>.<method_name>", true);
```

This crate lists no operations, so it accepts any key, and `is_unstable_operation` only says whether a switch is set.

### Proxy and Retries

`set_proxy_url` routes requests through a proxy, and `set_retry(true, max_retries)` retries failed requests with
exponential backoff.

### Optional Features

- **native-tls** (*enabled by default*): TLS through the `native-tls` crate.
- **rustls-tls**: TLS through the `rustls` crate.
- **zstd** (*enabled by default*): zstd request body compression.
- **retry** (*enabled by default*): request retries with exponential backoff.
- **wasm**: for `wasm32-unknown-unknown`, used with `--no-default-features`.

## Generated-code surface

Items hidden from the docs are called by generated packages; they keep backward compatibility within a core major and
are not meant for direct use: `urlencode`, `DDFormatter`, `build_client`, `encode_body`, `Configuration::auth_keys`,
`Configuration::get_operation_host_with_servers` and `Configuration::package_user_agent`.

Generated packages also use `Configuration`, `Error`, `ResponseContent`, `UnstableOperationDisabledError`,
`UnparsedObject` and `DEFAULT_USER_AGENT`.

A build has one core per major version. If your direct dependency on this crate has another major than a package's,
the two `Configuration` types differ and the build fails to compile.

## Author

support@datadoghq.com
