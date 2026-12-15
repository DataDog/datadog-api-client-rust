// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.
use lazy_static::lazy_static;
use reqwest::header::{HeaderMap, HeaderValue};
use std::collections::HashMap;
use std::env;

#[derive(Debug, Clone)]
pub struct ServerVariable {
    pub description: String,
    pub default_value: String,
    pub enum_values: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ServerConfiguration {
    pub url: String,
    pub description: String,
    pub variables: HashMap<String, ServerVariable>,
}

impl ServerConfiguration {
    pub fn get_url(&self, variables: &HashMap<String, String>) -> String {
        let mut url = self.url.clone();
        for (name, variable) in &self.variables {
            let value = variables.get(name).unwrap_or(&variable.default_value);
            if !variable.enum_values.contains(value) && !variable.enum_values.is_empty() {
                panic!("Value {value} for variable {name} is not in the enum values");
            }
            url = url.replace(&format!("{{{name}}}"), &value);
        }
        url
    }
}

#[derive(Debug, Clone)]
pub struct APIKey {
    pub key: String,
    pub prefix: String,
}

#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct Configuration {
    pub(crate) user_agent: String,
    pub(crate) unstable_operations: HashMap<String, bool>,
    #[doc(hidden)]
    pub auth_keys: HashMap<String, APIKey>,
    pub server_index: usize,
    pub server_variables: HashMap<String, String>,
    pub server_operation_index: HashMap<String, usize>,
    pub server_operation_variables: HashMap<String, HashMap<String, String>>,
    pub proxy_url: Option<String>,
    pub enable_retry: bool,
    pub max_retries: u32,
    pub(crate) is_iac: bool,
}

impl Configuration {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_operation_host(&self, operation_str: &str) -> String {
        self.get_operation_host_with_servers(operation_str, &SERVERS)
    }

    #[doc(hidden)]
    pub fn get_operation_host_with_servers(
        &self,
        operation_str: &str,
        servers: &[ServerConfiguration],
    ) -> String {
        let operation = operation_str.to_string();
        let server_index = self
            .server_operation_index
            .get(&operation)
            .unwrap_or(&self.server_index);
        let server_variables = self
            .server_operation_variables
            .get(&operation)
            .unwrap_or(&self.server_variables);
        servers
            .get(*server_index)
            .expect(&format!("Server index for operation {operation} not found"))
            .get_url(&server_variables)
    }

    pub fn set_unstable_operation_enabled(&mut self, operation: &str, enabled: bool) -> bool {
        self.unstable_operations
            .insert(operation.to_string(), enabled);
        true
    }

    pub fn is_unstable_operation_enabled(&self, operation: &str) -> bool {
        self.unstable_operations
            .get(operation)
            .copied()
            .unwrap_or(false)
    }

    pub fn is_unstable_operation(&self, operation: &str) -> bool {
        if self.unstable_operations.contains_key(operation) {
            return true;
        }

        false
    }

    pub fn set_auth_key(&mut self, operation_str: &str, api_key: APIKey) {
        self.auth_keys.insert(operation_str.to_string(), api_key);
    }

    pub fn set_proxy_url(&mut self, proxy_url: Option<String>) {
        self.proxy_url = proxy_url;
    }

    pub fn set_retry(&mut self, enable_retry: bool, max_retries: u32) {
        self.enable_retry = enable_retry;
        self.max_retries = max_retries;
    }

    pub fn set_is_iac(&mut self, is_iac: bool) {
        self.is_iac = is_iac;
    }

    pub(crate) fn apply_headers(&self, builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
        if !self.is_iac {
            return builder;
        }
        let mut default_headers = HeaderMap::new();
        default_headers.insert(MANAGED_BY_HEADER_NAME, HeaderValue::from_static("iac"));
        builder.default_headers(default_headers)
    }

    #[doc(hidden)]
    pub fn package_user_agent(&self, package_id: &str, package_version: &str) -> String {
        format!(
            "datadog-api-client-rust/{package_id}/{package_version} {}",
            self.user_agent
        )
    }
}

impl Default for Configuration {
    fn default() -> Self {
        let unstable_operations = HashMap::new();
        let mut auth_keys: HashMap<String, APIKey> = HashMap::new();
        auth_keys.insert(
            "apiKeyAuth".to_owned(),
            APIKey {
                key: env::var("DD_API_KEY").unwrap_or_default(),
                prefix: "".to_owned(),
            },
        );
        auth_keys.insert(
            "appKeyAuth".to_owned(),
            APIKey {
                key: env::var("DD_APP_KEY").unwrap_or_default(),
                prefix: "".to_owned(),
            },
        );

        Self {
            user_agent: DEFAULT_USER_AGENT.clone(),
            unstable_operations,
            auth_keys,
            server_index: 0,
            server_variables: HashMap::from([(
                "site".into(),
                env::var("DD_SITE").unwrap_or("datadoghq.com".into()),
            )]),
            server_operation_index: HashMap::new(),
            server_operation_variables: HashMap::new(),
            proxy_url: None,
            enable_retry: false,
            max_retries: 3,
            is_iac: false,
        }
    }
}

pub(crate) const MANAGED_BY_HEADER_NAME: &str = "X-Datadog-Managed-By";

lazy_static! {
    pub static ref DEFAULT_USER_AGENT: String = format!(
        "core/{} (rust {}; os {}; arch {})",
        option_env!("CARGO_PKG_VERSION").unwrap_or("?"),
        option_env!("DD_RUSTC_VERSION").unwrap_or("?"),
        env::consts::OS,
        env::consts::ARCH,
    );
    static ref SERVERS: Vec<ServerConfiguration> = {
        vec![
            ServerConfiguration {
                url: "https://{subdomain}.{site}".into(),
                description: "No description provided".into(),
                variables: HashMap::from([
                    (
                        "site".into(),
                        ServerVariable {
                            description: "The regional site for Datadog customers.".into(),
                            default_value: "datadoghq.com".into(),
                            enum_values: vec![
                                "datadoghq.com".into(),
                                "us3.datadoghq.com".into(),
                                "us5.datadoghq.com".into(),
                                "ap1.datadoghq.com".into(),
                                "ap2.datadoghq.com".into(),
                                "uk1.datadoghq.com".into(),
                                "datadoghq.eu".into(),
                                "ddog-gov.com".into(),
                                "us2.ddog-gov.com".into(),
                                "uk1.datadoghq.com".into(),
                            ],
                        },
                    ),
                    (
                        "subdomain".into(),
                        ServerVariable {
                            description: "The subdomain where the API is deployed.".into(),
                            default_value: "api".into(),
                            enum_values: vec![],
                        },
                    ),
                ]),
            },
            ServerConfiguration {
                url: "{protocol}://{name}".into(),
                description: "No description provided".into(),
                variables: HashMap::from([
                    (
                        "name".into(),
                        ServerVariable {
                            description: "Full site DNS name.".into(),
                            default_value: "api.datadoghq.com".into(),
                            enum_values: vec![],
                        },
                    ),
                    (
                        "protocol".into(),
                        ServerVariable {
                            description: "The protocol for accessing the API.".into(),
                            default_value: "https".into(),
                            enum_values: vec![],
                        },
                    ),
                ]),
            },
            ServerConfiguration {
                url: "https://{subdomain}.{site}".into(),
                description: "No description provided".into(),
                variables: HashMap::from([
                    (
                        "site".into(),
                        ServerVariable {
                            description: "Any Datadog deployment.".into(),
                            default_value: "datadoghq.com".into(),
                            enum_values: vec![],
                        },
                    ),
                    (
                        "subdomain".into(),
                        ServerVariable {
                            description: "The subdomain where the API is deployed.".into(),
                            default_value: "api".into(),
                            enum_values: vec![],
                        },
                    ),
                ]),
            },
        ]
    };
}
