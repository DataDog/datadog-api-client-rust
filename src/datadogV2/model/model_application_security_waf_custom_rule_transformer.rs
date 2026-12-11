// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ApplicationSecurityWafCustomRuleTransformer {
    KEYS_ONLY,
    VALUES_ONLY,
    LOWERCASE,
    REMOVE_NULLS,
    COMPRESS_WHITESPACE,
    NORMALIZE_PATH,
    NORMALIZE_PATH_WIN,
    URL_DECODE,
    URL_DECODE_IIS,
    CSS_DECODE,
    JS_DECODE,
    HTML_ENTITY_DECODE,
    BASE64_DECODE,
    BASE64URL_DECODE,
    BASE64_ENCODE,
    SHELL_UNESCAPE,
    URL_BASENAME,
    URL_PATH,
    URL_QUERYSTRING,
    REMOVE_COMMENTS,
    UNICODE_NORMALIZE,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for ApplicationSecurityWafCustomRuleTransformer {
    fn to_string(&self) -> String {
        match self {
            Self::KEYS_ONLY => String::from("keys_only"),
            Self::VALUES_ONLY => String::from("values_only"),
            Self::LOWERCASE => String::from("lowercase"),
            Self::REMOVE_NULLS => String::from("remove_nulls"),
            Self::COMPRESS_WHITESPACE => String::from("compress_whitespace"),
            Self::NORMALIZE_PATH => String::from("normalize_path"),
            Self::NORMALIZE_PATH_WIN => String::from("normalize_path_win"),
            Self::URL_DECODE => String::from("url_decode"),
            Self::URL_DECODE_IIS => String::from("url_decode_iis"),
            Self::CSS_DECODE => String::from("css_decode"),
            Self::JS_DECODE => String::from("js_decode"),
            Self::HTML_ENTITY_DECODE => String::from("html_entity_decode"),
            Self::BASE64_DECODE => String::from("base64_decode"),
            Self::BASE64URL_DECODE => String::from("base64url_decode"),
            Self::BASE64_ENCODE => String::from("base64_encode"),
            Self::SHELL_UNESCAPE => String::from("shell_unescape"),
            Self::URL_BASENAME => String::from("url_basename"),
            Self::URL_PATH => String::from("url_path"),
            Self::URL_QUERYSTRING => String::from("url_querystring"),
            Self::REMOVE_COMMENTS => String::from("remove_comments"),
            Self::UNICODE_NORMALIZE => String::from("unicode_normalize"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for ApplicationSecurityWafCustomRuleTransformer {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::UnparsedObject(v) => v.serialize(serializer),
            _ => serializer.serialize_str(self.to_string().as_str()),
        }
    }
}

impl<'de> Deserialize<'de> for ApplicationSecurityWafCustomRuleTransformer {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "keys_only" => Self::KEYS_ONLY,
            "values_only" => Self::VALUES_ONLY,
            "lowercase" => Self::LOWERCASE,
            "remove_nulls" => Self::REMOVE_NULLS,
            "compress_whitespace" => Self::COMPRESS_WHITESPACE,
            "normalize_path" => Self::NORMALIZE_PATH,
            "normalize_path_win" => Self::NORMALIZE_PATH_WIN,
            "url_decode" => Self::URL_DECODE,
            "url_decode_iis" => Self::URL_DECODE_IIS,
            "css_decode" => Self::CSS_DECODE,
            "js_decode" => Self::JS_DECODE,
            "html_entity_decode" => Self::HTML_ENTITY_DECODE,
            "base64_decode" => Self::BASE64_DECODE,
            "base64url_decode" => Self::BASE64URL_DECODE,
            "base64_encode" => Self::BASE64_ENCODE,
            "shell_unescape" => Self::SHELL_UNESCAPE,
            "url_basename" => Self::URL_BASENAME,
            "url_path" => Self::URL_PATH,
            "url_querystring" => Self::URL_QUERYSTRING,
            "remove_comments" => Self::REMOVE_COMMENTS,
            "unicode_normalize" => Self::UNICODE_NORMALIZE,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
