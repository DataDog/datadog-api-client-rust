// Unless explicitly stated otherwise all files in this repository are licensed under the Apache-2.0 License.
// This product includes software developed at Datadog (https://www.datadoghq.com/).
// Copyright 2019-Present Datadog, Inc.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecurityIaCCustomRuleCategory {
    ACCESS_CONTROL,
    AVAILABILITY,
    BACKUP,
    BEST_PRACTICES,
    BILL_OF_MATERIALS,
    BUILD_PROCESS,
    ENCRYPTION,
    INSECURE_CONFIGURATIONS,
    INSECURE_DEFAULTS,
    LEAST_PRIVILEGE,
    NETWORKING_AND_FIREWALL,
    OBSERVABILITY,
    RESOURCE_MANAGEMENT,
    SECRET_MANAGEMENT,
    STRUCTURE_AND_SEMANTICS,
    SUPPLY_CHAIN,
    UnparsedObject(crate::datadog::UnparsedObject),
}

impl ToString for SecurityIaCCustomRuleCategory {
    fn to_string(&self) -> String {
        match self {
            Self::ACCESS_CONTROL => String::from("access_control"),
            Self::AVAILABILITY => String::from("availability"),
            Self::BACKUP => String::from("backup"),
            Self::BEST_PRACTICES => String::from("best_practices"),
            Self::BILL_OF_MATERIALS => String::from("bill_of_materials"),
            Self::BUILD_PROCESS => String::from("build_process"),
            Self::ENCRYPTION => String::from("encryption"),
            Self::INSECURE_CONFIGURATIONS => String::from("insecure_configurations"),
            Self::INSECURE_DEFAULTS => String::from("insecure_defaults"),
            Self::LEAST_PRIVILEGE => String::from("least_privilege"),
            Self::NETWORKING_AND_FIREWALL => String::from("networking_and_firewall"),
            Self::OBSERVABILITY => String::from("observability"),
            Self::RESOURCE_MANAGEMENT => String::from("resource_management"),
            Self::SECRET_MANAGEMENT => String::from("secret_management"),
            Self::STRUCTURE_AND_SEMANTICS => String::from("structure_and_semantics"),
            Self::SUPPLY_CHAIN => String::from("supply_chain"),
            Self::UnparsedObject(v) => v.value.to_string(),
        }
    }
}

impl Serialize for SecurityIaCCustomRuleCategory {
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

impl<'de> Deserialize<'de> for SecurityIaCCustomRuleCategory {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s: String = String::deserialize(deserializer)?;
        Ok(match s.as_str() {
            "access_control" => Self::ACCESS_CONTROL,
            "availability" => Self::AVAILABILITY,
            "backup" => Self::BACKUP,
            "best_practices" => Self::BEST_PRACTICES,
            "bill_of_materials" => Self::BILL_OF_MATERIALS,
            "build_process" => Self::BUILD_PROCESS,
            "encryption" => Self::ENCRYPTION,
            "insecure_configurations" => Self::INSECURE_CONFIGURATIONS,
            "insecure_defaults" => Self::INSECURE_DEFAULTS,
            "least_privilege" => Self::LEAST_PRIVILEGE,
            "networking_and_firewall" => Self::NETWORKING_AND_FIREWALL,
            "observability" => Self::OBSERVABILITY,
            "resource_management" => Self::RESOURCE_MANAGEMENT,
            "secret_management" => Self::SECRET_MANAGEMENT,
            "structure_and_semantics" => Self::STRUCTURE_AND_SEMANTICS,
            "supply_chain" => Self::SUPPLY_CHAIN,
            _ => Self::UnparsedObject(crate::datadog::UnparsedObject {
                value: serde_json::Value::String(s.into()),
            }),
        })
    }
}
