use std::error::Error;
use std::fmt;

use serde::{Deserialize, Serialize};

pub const SECRET_REFERENCE_VERSION: &str = "secret_ref_v1";
pub const SECRET_KEYRING_SERVICE: &str = "overleaf-account-switcher";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SecretStorageStatus {
    pub mode: &'static str,
    pub encrypted: bool,
    pub backend: &'static str,
    pub sensitive_fields: Vec<SecretFieldSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SecretFieldSpec {
    pub store: &'static str,
    pub json_path: &'static str,
    pub category: &'static str,
    pub target_store: &'static str,
    pub target_key_template: &'static str,
    pub ref_json_field: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretReference {
    pub version: String,
    pub backend: String,
    pub key: String,
    pub category: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretBackendError {
    BackendUnavailable {
        backend: String,
        message: String,
    },
    InvalidReference {
        expected_backend: String,
        actual_backend: String,
        key: String,
    },
    SecretNotFound {
        key: String,
    },
    OperationFailed {
        operation: &'static str,
        key: String,
        message: String,
    },
}

pub trait SecretBackend {
    fn backend_id(&self) -> &str;
    fn write_secret(
        &self,
        reference: &SecretReference,
        value: &str,
    ) -> Result<(), SecretBackendError>;
    fn read_secret(&self, reference: &SecretReference) -> Result<String, SecretBackendError>;
    fn delete_secret(&self, reference: &SecretReference) -> Result<(), SecretBackendError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemKeyringSecretBackend {
    service: String,
}

impl SecretStorageStatus {
    pub fn ref_secret_backend() -> Self {
        Self {
            mode: "ref_secret_backend",
            encrypted: true,
            backend: Self::ref_backend_id(),
            sensitive_fields: internal_ref_secret_fields(),
        }
    }

    pub fn ref_backend_id() -> &'static str {
        "system_keyring_or_encrypted_store"
    }
}

impl SecretReference {
    pub fn new(category: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            version: SECRET_REFERENCE_VERSION.to_string(),
            backend: SecretStorageStatus::ref_backend_id().to_string(),
            key: key.into(),
            category: category.into(),
        }
    }
}

impl fmt::Display for SecretBackendError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BackendUnavailable { backend, message } => {
                write!(formatter, "secret backend {backend} is unavailable: {message}")
            }
            Self::InvalidReference {
                expected_backend,
                actual_backend,
                key,
            } => write!(
                formatter,
                "secret reference {key} targets backend {actual_backend}, expected {expected_backend}"
            ),
            Self::SecretNotFound { key } => write!(formatter, "secret not found: {key}"),
            Self::OperationFailed {
                operation,
                key,
                message,
            } => write!(formatter, "secret {operation} failed for {key}: {message}"),
        }
    }
}

impl Error for SecretBackendError {}

impl Default for SystemKeyringSecretBackend {
    fn default() -> Self {
        Self::new(SECRET_KEYRING_SERVICE)
    }
}

impl SystemKeyringSecretBackend {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }

    pub fn service_name(&self) -> &str {
        &self.service
    }

    fn with_entry<T>(
        &self,
        reference: &SecretReference,
        operation: &'static str,
        action: impl FnOnce(&keyring::Entry) -> keyring::Result<T>,
    ) -> Result<T, SecretBackendError> {
        validate_secret_reference(self.backend_id(), reference)?;
        // Windows 凭据并发写入后可能读到旧值，迁移和实际读写需一起串行执行。
        #[cfg(windows)]
        let _guard = {
            static ACCESS: std::sync::Mutex<()> = std::sync::Mutex::new(());
            ACCESS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        let entry = system_keyring_entry(&self.service, reference)
            .map_err(|error| keyring_operation_error("open", &reference.key, error))?;
        action(&entry).map_err(|error| keyring_operation_error(operation, &reference.key, error))
    }
}

impl SecretBackend for SystemKeyringSecretBackend {
    fn backend_id(&self) -> &str {
        SecretStorageStatus::ref_backend_id()
    }

    fn write_secret(
        &self,
        reference: &SecretReference,
        value: &str,
    ) -> Result<(), SecretBackendError> {
        self.with_entry(reference, "write", |entry| entry.set_password(value))
    }

    fn read_secret(&self, reference: &SecretReference) -> Result<String, SecretBackendError> {
        self.with_entry(reference, "read", keyring::Entry::get_password)
    }

    fn delete_secret(&self, reference: &SecretReference) -> Result<(), SecretBackendError> {
        self.with_entry(reference, "delete", |entry| match entry.delete_credential() {
            Err(keyring::Error::NoEntry) => Ok(()),
            result => result,
        })
    }
}

pub fn validate_secret_reference(
    expected_backend: &str,
    reference: &SecretReference,
) -> Result<(), SecretBackendError> {
    if reference.backend == expected_backend {
        Ok(())
    } else {
        Err(SecretBackendError::InvalidReference {
            expected_backend: expected_backend.to_string(),
            actual_backend: reference.backend.clone(),
            key: reference.key.clone(),
        })
    }
}

fn system_keyring_entry(
    service: &str,
    reference: &SecretReference,
) -> keyring::Result<keyring::Entry> {
    #[cfg(not(windows))]
    {
        keyring::Entry::new(service, &reference.key)
    }
    #[cfg(windows)]
    {
        // Windows 的凭据目标名不区分大小写，按字节编码后再交给密钥库。
        let encoded: String = reference
            .key
            .bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let target = format!("ref:{encoded}.{service}");
        let entry = keyring::Entry::new_with_target(&target, service, &reference.key)?;
        match entry.get_attributes() {
            Ok(_) => return Ok(entry),
            Err(keyring::Error::NoEntry) => {}
            Err(error) => return Err(error),
        }
        let legacy = keyring::Entry::new(service, &reference.key)?;
        match legacy.get_attributes() {
            // 只迁移精确归属的旧凭据，避免将另一个大小写别名的值带过来。
            Ok(attributes) if attributes.get("username") == Some(&reference.key) => {
                entry.set_password(&legacy.get_password()?)?;
                legacy.delete_credential()?;
            }
            Ok(_) | Err(keyring::Error::NoEntry) => {}
            Err(error) => return Err(error),
        }
        Ok(entry)
    }
}

fn keyring_operation_error(
    operation: &'static str,
    key: &str,
    error: keyring::Error,
) -> SecretBackendError {
    if matches!(error, keyring::Error::NoEntry) {
        SecretBackendError::SecretNotFound {
            key: key.to_string(),
        }
    } else {
        SecretBackendError::OperationFailed {
            operation,
            key: key.to_string(),
            message: format!("{error:?}"),
        }
    }
}

pub fn secret_key_component(value: &str) -> String {
    // 独立命名空间与逐字节编码同时避免旧转义歧义、大小写折叠和 Unicode 归一化。
    let mut output = String::from("~");
    for byte in value.as_bytes() {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}

pub fn legacy_account_secret_key(
    alias: &str,
    category: &str,
    cookie_name: Option<&str>,
) -> Option<String> {
    fn unambiguous(value: &str) -> bool {
        !value.is_empty()
            && value != "unknown"
            && value.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b'@')
            })
            && !value.as_bytes().windows(5).any(|part| {
                part[0] == b'_'
                    && part[1] == b'x'
                    && part[2].is_ascii_hexdigit()
                    && part[3].is_ascii_hexdigit()
                    && part[4] == b'_'
            })
    }
    // 旧转义键无法区分原始别名与转义字面量，不能猜测其凭据归属。
    if !unambiguous(alias) {
        return None;
    }
    match (category, cookie_name) {
        ("password" | "git_token", None) => Some(format!("account:{alias}:{category}")),
        ("cookie", Some(name)) if unambiguous(name) => {
            Some(format!("account:{alias}:cookie:{name}"))
        }
        _ => None,
    }
}

pub fn account_password_secret_key(alias: &str) -> String {
    format!("account:{}:password", secret_key_component(alias))
}

pub fn account_cookie_secret_key(alias: &str, cookie_name: &str) -> String {
    format!(
        "account:{}:cookie:{}",
        secret_key_component(alias),
        secret_key_component(cookie_name)
    )
}

pub fn account_git_token_secret_key(alias: &str) -> String {
    format!("account:{}:git_token", secret_key_component(alias))
}

pub fn card_secret_fingerprint(index: usize) -> String {
    format!("idx{}", index + 1)
}

pub fn card_number_secret_key(fingerprint: &str) -> String {
    format!("card:{}:number", secret_key_component(fingerprint))
}

pub fn card_cvc_secret_key(fingerprint: &str) -> String {
    format!("card:{}:cvc", secret_key_component(fingerprint))
}

pub fn current_secret_storage_status() -> SecretStorageStatus {
    SecretStorageStatus::ref_secret_backend()
}

pub fn internal_ref_secret_fields() -> Vec<SecretFieldSpec> {
    vec![
        SecretFieldSpec {
            store: "accounts.json",
            json_path: "$.accounts.*.password",
            category: "password",
            target_store: SecretStorageStatus::ref_backend_id(),
            target_key_template: "account:{alias}:password",
            ref_json_field: "password_ref",
        },
        SecretFieldSpec {
            store: "accounts.json",
            json_path: "$.accounts.*.cookies.*",
            category: "cookie",
            target_store: SecretStorageStatus::ref_backend_id(),
            target_key_template: "account:{alias}:cookie:{cookie_name}",
            ref_json_field: "cookie_ref",
        },
        SecretFieldSpec {
            store: "accounts.json",
            json_path: "$.accounts.*.git_token",
            category: "git_token",
            target_store: SecretStorageStatus::ref_backend_id(),
            target_key_template: "account:{alias}:git_token",
            ref_json_field: "git_token_ref",
        },
        SecretFieldSpec {
            store: "data/cards.json",
            json_path: "$.cards[].number",
            category: "card_number",
            target_store: SecretStorageStatus::ref_backend_id(),
            target_key_template: "card:{fingerprint}:number",
            ref_json_field: "number_ref",
        },
        SecretFieldSpec {
            store: "data/cards.json",
            json_path: "$.cards[].cvc",
            category: "card_cvc",
            target_store: SecretStorageStatus::ref_backend_id(),
            target_key_template: "card:{fingerprint}:cvc",
            ref_json_field: "cvc_ref",
        },
    ]
}
