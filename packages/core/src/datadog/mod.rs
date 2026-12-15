use flate2::{
    write::{GzEncoder, ZlibEncoder},
    Compression,
};
use reqwest::header::HeaderValue;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::error;
use std::fmt;
use std::io::Write;

mod configuration;
pub use configuration::{
    APIKey, Configuration, ServerConfiguration, ServerVariable, DEFAULT_USER_AGENT,
};

#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    pub content: String,
    pub entity: Option<T>,
}

#[derive(Debug, Clone)]
pub struct UnstableOperationDisabledError {
    pub msg: String,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    ReqwestMiddleware(reqwest_middleware::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
    UnstableOperationDisabledError(UnstableOperationDisabledError),
}

impl<T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::ReqwestMiddleware(e) => ("reqwest_middleware", e.to_string()),
            Error::Serde(e) => ("serde", e.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
            Error::UnstableOperationDisabledError(e) => {
                ("unstable_operation_disabled", e.msg.to_string())
            }
        };
        write!(f, "error in {}: {}", module, e)
    }
}

impl<T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::ReqwestMiddleware(e) => e,
            Error::Serde(e) => e,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
            Error::UnstableOperationDisabledError(_) => return None,
        })
    }
}

impl<T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl<T> From<reqwest_middleware::Error> for Error<T> {
    fn from(e: reqwest_middleware::Error) -> Self {
        Error::ReqwestMiddleware(e)
    }
}

impl<T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

impl<T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

#[doc(hidden)]
pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

#[doc(hidden)]
pub struct DDFormatter;

impl serde_json::ser::Formatter for DDFormatter {
    fn write_f64<W>(&mut self, writer: &mut W, value: f64) -> std::io::Result<()>
    where
        W: ?Sized + std::io::Write,
    {
        write!(writer, "{}", value.to_string())
    }
}

#[doc(hidden)]
pub fn build_client(config: &Configuration) -> reqwest_middleware::ClientWithMiddleware {
    let reqwest_client_builder = {
        let builder = config.apply_headers(reqwest::Client::builder());
        #[cfg(not(target_arch = "wasm32"))]
        let builder = if let Some(proxy_url) = &config.proxy_url {
            builder.proxy(reqwest::Proxy::all(proxy_url).expect("Failed to parse proxy URL"))
        } else {
            builder
        };
        builder
    };

    let middleware_client_builder = {
        let builder =
            reqwest_middleware::ClientBuilder::new(reqwest_client_builder.build().unwrap());
        #[cfg(feature = "retry")]
        let builder = if config.enable_retry {
            struct RetryableStatus;
            impl reqwest_retry::RetryableStrategy for RetryableStatus {
                fn handle(
                    &self,
                    res: &Result<reqwest::Response, reqwest_middleware::Error>,
                ) -> Option<reqwest_retry::Retryable> {
                    match res {
                        Ok(success) => reqwest_retry::default_on_request_success(success),
                        Err(_) => None,
                    }
                }
            }
            let backoff_policy = reqwest_retry::policies::ExponentialBackoff::builder()
                .build_with_max_retries(config.max_retries);

            let retry_middleware =
                reqwest_retry::RetryTransientMiddleware::new_with_policy_and_strategy(
                    backoff_policy,
                    RetryableStatus,
                );

            builder.with(retry_middleware)
        } else {
            builder
        };
        builder
    };

    let client = middleware_client_builder.build();
    client
}

#[doc(hidden)]
pub fn encode_body(
    content_encoding: Option<&HeaderValue>,
    body: Vec<u8>,
) -> std::io::Result<Vec<u8>> {
    match content_encoding.map(|value| value.to_str().unwrap_or_default()) {
        Some("gzip") => {
            let mut enc = GzEncoder::new(Vec::new(), Compression::default());
            enc.write_all(body.as_slice())?;
            enc.finish()
        }
        Some("deflate") => {
            let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
            enc.write_all(body.as_slice())?;
            enc.finish()
        }
        #[cfg(feature = "zstd")]
        Some("zstd1") => {
            let mut enc = zstd::stream::Encoder::new(Vec::new(), 0)?;
            enc.write_all(body.as_slice())?;
            enc.finish()
        }
        _ => Ok(body),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnparsedObject {
    pub value: serde_json::Value,
}

impl<'de> Deserialize<'de> for UnparsedObject {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let val: serde_json::Value = Deserialize::deserialize(deserializer)?;
        Ok(UnparsedObject { value: val })
    }
}

impl Serialize for UnparsedObject {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}
