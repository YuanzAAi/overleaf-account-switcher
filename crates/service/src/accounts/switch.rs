use overleaf_browser::{
    CookiePayload, ExtensionBridgeSession, ExtensionClient, ExtensionCommand, ExtensionResponse,
};
use overleaf_storage::{AccountStore, AccountsDocument, SecretBackend};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::account_secrets::{
    resolve_account_cookies_for_recovery, write_account_cookie_secrets_tracked,
    AccountSecretStoreError, AccountSecretWriteJournal,
};
use crate::account_session::AccountSessionSnapshot;
use crate::{
    detect_browser_profile_account, AccountSessionError, AccountSessionIdentityValidator,
    BrowserProfileSessionInspector, ProjectMigrationControl, ProjectMigrationError,
    ProjectMigrationExecutor, ProjectMigrationReport,
};

const OVERLEAF_SESSION_COOKIE_NAME: &str = "overleaf_session2";

#[derive(Debug, Clone, PartialEq)]
pub struct AccountSwitchExtensionPlan {
    pub alias: String,
    pub email: Option<String>,
    pub current_before: Option<String>,
    pub migrate_projects: bool,
    pub commands: Vec<ExtensionCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountSwitchPlanReport {
    pub alias: String,
    pub email: Option<String>,
    pub current_before: Option<String>,
    pub migrate_projects: bool,
    pub command_count: usize,
    pub commands: Vec<AccountSwitchCommandSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AccountSwitchExecutionReport {
    pub plan: AccountSwitchPlanReport,
    pub project_migration: Option<ProjectMigrationReport>,
    pub executed_count: usize,
    pub current_before: Option<String>,
    pub current_after: Option<String>,
    pub responses: Vec<AccountSwitchResponseSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountSwitchCommandSummary {
    pub action: &'static str,
    pub request_id: Option<String>,
    pub cookie_name: Option<String>,
    pub cookie_present: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AccountSwitchResponseSummary {
    pub action: &'static str,
    pub request_id: String,
    pub success: bool,
    pub message: Option<String>,
    pub refreshed: Option<u32>,
    pub expiration_date: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountSwitchError {
    Io {
        message: String,
    },
    AccountAliasNotFound {
        alias: String,
    },
    MissingSessionCookie {
        alias: String,
    },
    SecretReadFailed {
        alias: String,
        category: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AccountSwitchExecutionError {
    Plan(AccountSwitchError),
    Session(AccountSessionError),
    Bridge {
        message: String,
    },
    ProjectMigrationNotConfigured,
    ProjectMigration(ProjectMigrationError),
    CommandFailed {
        action: &'static str,
        request_id: String,
        message: String,
    },
}

impl AccountSwitchExecutionError {
    pub(crate) fn requires_cookie_recovery(&self) -> bool {
        match self {
            Self::Plan(AccountSwitchError::MissingSessionCookie { .. }) => true,
            Self::Session(error) => error.requires_cookie_recovery(),
            Self::CommandFailed {
                action, message, ..
            } => {
                matches!(*action, "get_cookie" | "get_cookie_expiry")
                    && message.trim() == "Cookie不存在"
            }
            _ => false,
        }
    }
}

#[async_trait::async_trait]
pub trait AccountSwitchCommandExecutor {
    async fn execute_extension_command(
        &self,
        command: ExtensionCommand,
    ) -> Result<ExtensionResponse, AccountSwitchExecutionError>;

    async fn extension_client_count(&self) -> Option<usize> {
        None
    }

    fn extension_client_count_sync(&self) -> Option<usize> {
        None
    }

    fn extension_clients(&self) -> Option<Vec<ExtensionClient>> {
        None
    }

    fn match_extension_profiles(&self, _profiles: &mut overleaf_browser::ChromeProfileDiscovery) {}

    fn for_extension_client(
        &self,
        _client: &ExtensionClient,
    ) -> Option<Arc<dyn AccountSwitchCommandExecutor + Send + Sync>> {
        None
    }
}

fn session_cookie<'a>(
    cookies: &'a BTreeMap<String, String>,
    alias: &str,
) -> Result<&'a str, AccountSwitchError> {
    cookies
        .get(OVERLEAF_SESSION_COOKIE_NAME)
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AccountSwitchError::MissingSessionCookie {
            alias: alias.to_string(),
        })
}

pub fn plan_account_switch(
    document: &AccountsDocument,
    alias: &str,
    migrate_projects: bool,
    secret_backend: &(dyn SecretBackend + Send + Sync),
) -> Result<AccountSwitchExtensionPlan, AccountSwitchError> {
    let alias = alias.trim();
    let record =
        document
            .accounts
            .get(alias)
            .ok_or_else(|| AccountSwitchError::AccountAliasNotFound {
                alias: alias.to_string(),
            })?;
    let cookies = resolve_account_cookies_for_recovery(record, alias, secret_backend)
        .map_err(AccountSwitchError::from_secret_store)?;
    let session_cookie = session_cookie(&cookies, alias)?;

    let now = unix_seconds();
    let mut bridge = ExtensionBridgeSession::new();
    let commands = vec![
        bridge.issue_set_cookie(CookiePayload::overleaf_session(
            session_cookie,
            record
                .cookie_expiry
                .filter(|expiry| expiry.is_finite() && *expiry > now),
        )),
        bridge.issue_refresh_tabs(),
        bridge.issue_get_cookie_expiry(),
    ];

    Ok(AccountSwitchExtensionPlan {
        alias: alias.to_string(),
        email: record.email.clone(),
        current_before: document.current.clone(),
        migrate_projects,
        commands,
    })
}

pub fn plan_account_switch_in_store(
    store: &AccountStore,
    alias: &str,
    migrate_projects: bool,
    secret_backend: &(dyn SecretBackend + Send + Sync),
) -> Result<AccountSwitchExtensionPlan, AccountSwitchError> {
    let document = store.load().map_err(|error| AccountSwitchError::Io {
        message: error.to_string(),
    })?;
    plan_account_switch(&document, alias, migrate_projects, secret_backend)
}

pub async fn execute_account_switch_in_store(
    store: &AccountStore,
    alias: &str,
    migrate_projects: bool,
    executor: &(dyn AccountSwitchCommandExecutor + Send + Sync),
    secret_backend: &(dyn SecretBackend + Send + Sync),
    session_identity_validator: &(dyn AccountSessionIdentityValidator + Send + Sync),
) -> Result<AccountSwitchExecutionReport, AccountSwitchExecutionError> {
    execute_account_switch_with_project_migration_in_store(
        store,
        alias,
        migrate_projects,
        executor,
        secret_backend,
        session_identity_validator,
        None,
    )
    .await
}

pub async fn execute_account_switch_with_project_migration_in_store(
    store: &AccountStore,
    alias: &str,
    migrate_projects: bool,
    executor: &(dyn AccountSwitchCommandExecutor + Send + Sync),
    secret_backend: &(dyn SecretBackend + Send + Sync),
    session_identity_validator: &(dyn AccountSessionIdentityValidator + Send + Sync),
    project_migration_executor: Option<&(dyn ProjectMigrationExecutor + Send + Sync)>,
) -> Result<AccountSwitchExecutionReport, AccountSwitchExecutionError> {
    execute_account_switch_with_project_migration_controlled_in_store(
        store,
        alias,
        migrate_projects,
        executor,
        secret_backend,
        session_identity_validator,
        project_migration_executor,
        None,
    )
    .await
}

#[expect(
    clippy::too_many_arguments,
    reason = "Preserve the public switch API; internal calls use AccountSwitchContext"
)]
pub async fn execute_account_switch_with_project_migration_controlled_in_store(
    store: &AccountStore,
    alias: &str,
    migrate_projects: bool,
    executor: &(dyn AccountSwitchCommandExecutor + Send + Sync),
    secret_backend: &(dyn SecretBackend + Send + Sync),
    session_identity_validator: &(dyn AccountSessionIdentityValidator + Send + Sync),
    project_migration_executor: Option<&(dyn ProjectMigrationExecutor + Send + Sync)>,
    project_migration_control: Option<&(dyn ProjectMigrationControl + Send + Sync)>,
) -> Result<AccountSwitchExecutionReport, AccountSwitchExecutionError> {
    execute_account_switch_with_commit_lock(
        store,
        alias,
        migrate_projects,
        AccountSwitchContext {
            executor,
            secret_backend,
            session_identity_validator,
            browser_profile_inspector: None,
            project_migration_executor,
            project_migration_control,
            commit_lock: None,
            incognito: false,
        },
    )
    .await
}

pub(crate) struct AccountSwitchContext<'a> {
    pub executor: &'a (dyn AccountSwitchCommandExecutor + Send + Sync),
    pub secret_backend: &'a (dyn SecretBackend + Send + Sync),
    pub session_identity_validator: &'a (dyn AccountSessionIdentityValidator + Send + Sync),
    pub browser_profile_inspector: Option<&'a (dyn BrowserProfileSessionInspector + Send + Sync)>,
    pub project_migration_executor: Option<&'a (dyn ProjectMigrationExecutor + Send + Sync)>,
    pub project_migration_control: Option<&'a (dyn ProjectMigrationControl + Send + Sync)>,
    pub commit_lock: Option<&'a Mutex<()>>,
    pub incognito: bool,
}

pub(crate) async fn execute_account_switch_with_commit_lock(
    store: &AccountStore,
    alias: &str,
    migrate_projects: bool,
    context: AccountSwitchContext<'_>,
) -> Result<AccountSwitchExecutionReport, AccountSwitchExecutionError> {
    let AccountSwitchContext {
        executor,
        secret_backend,
        session_identity_validator,
        browser_profile_inspector,
        project_migration_executor,
        project_migration_control,
        commit_lock,
        incognito,
    } = context;
    let (document, mut plan) = validated_switch_plan(
        store,
        alias,
        migrate_projects,
        secret_backend,
        session_identity_validator,
        commit_lock,
    )
    .await?;
    if let Some(control) = project_migration_control {
        plan.current_before = control.current_alias(&document).map(str::to_owned);
    }

    let project_migration = if migrate_projects {
        let Some(project_migration_executor) = project_migration_executor else {
            return Err(AccountSwitchExecutionError::ProjectMigrationNotConfigured);
        };
        // 同一档案可在选择项目或恢复目标账号期间手动更换登录账号。
        if let Some(inspector) = browser_profile_inspector {
            let active = detect_browser_profile_account(&document, executor, inspector)
                .await
                .map_err(|_| AccountSwitchExecutionError::Bridge {
                    message: "无法确认迁移来源，请在所选 Chrome 档案中重检账号".into(),
                })?;
            if active.saved_alias.is_none() || active.saved_alias != plan.current_before {
                return Err(AccountSwitchExecutionError::Bridge {
                    message: "当前账号已改变，请重新选择迁移项目".into(),
                });
            }
        }
        let migration = match project_migration_control {
            Some(control) => {
                project_migration_executor
                    .migrate_projects_with_control(store, &plan.alias, secret_backend, control)
                    .await
            }
            None => {
                project_migration_executor
                    .migrate_projects(store, &plan.alias, secret_backend)
                    .await
            }
        }
        .map_err(AccountSwitchExecutionError::ProjectMigration)?;
        Some(migration)
    } else {
        None
    };

    let mut responses = Vec::with_capacity(plan.commands.len());
    for command in plan.commands.iter().cloned() {
        if project_migration_control.is_some_and(|control| control.is_cancel_requested()) {
            return Err(AccountSwitchExecutionError::ProjectMigration(
                ProjectMigrationError::Cancelled,
            ));
        }
        let action = command_action(&command);
        let response = executor.execute_extension_command(command).await?;
        let summary = response_summary(action, &response);
        if !response.success {
            return Err(AccountSwitchExecutionError::CommandFailed {
                action,
                request_id: response.request_id,
                message: response
                    .message
                    .unwrap_or_else(|| "extension command failed".to_string()),
            });
        }
        responses.push(summary);
    }

    // 网络操作结束后再持锁读取，避免覆盖其他账号在此期间保存的结果。
    let _guard = lock_switch_commit(commit_lock)?;
    let mut document = store.load().map_err(switch_io_error)?;
    if !document.accounts.contains_key(&plan.alias) {
        return Err(AccountSwitchExecutionError::Plan(
            AccountSwitchError::AccountAliasNotFound { alias: plan.alias },
        ));
    }
    let current_before = plan.current_before.clone();
    if !incognito {
        document.current = Some(plan.alias.clone());
        store.save(&document).map_err(switch_io_error)?;
    }

    Ok(AccountSwitchExecutionReport {
        plan: plan.redacted_report(),
        project_migration,
        executed_count: responses.len(),
        current_before,
        current_after: Some(plan.alias),
        responses,
    })
}

fn unix_seconds() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

fn switch_io_error(error: std::io::Error) -> AccountSwitchExecutionError {
    AccountSwitchExecutionError::Plan(AccountSwitchError::Io {
        message: error.to_string(),
    })
}

fn lock_switch_commit(
    lock: Option<&Mutex<()>>,
) -> Result<Option<std::sync::MutexGuard<'_, ()>>, AccountSwitchExecutionError> {
    lock.map(Mutex::lock)
        .transpose()
        .map_err(|_| switch_io_error(std::io::Error::other("account commit lock poisoned")))
}

async fn validated_switch_plan(
    store: &AccountStore,
    alias: &str,
    migrate_projects: bool,
    secret_backend: &(dyn SecretBackend + Send + Sync),
    session_identity_validator: &(dyn AccountSessionIdentityValidator + Send + Sync),
    commit_lock: Option<&Mutex<()>>,
) -> Result<(AccountsDocument, AccountSwitchExtensionPlan), AccountSwitchExecutionError> {
    let alias = alias.trim();
    let missing = || {
        AccountSwitchExecutionError::Plan(AccountSwitchError::AccountAliasNotFound {
            alias: alias.to_string(),
        })
    };
    let snapshot = {
        let _guard = lock_switch_commit(commit_lock)?;
        let document = store.load().map_err(switch_io_error)?;
        let record = document.accounts.get(alias).ok_or_else(missing)?;
        let cookies = resolve_account_cookies_for_recovery(record, alias, secret_backend)
            .map_err(AccountSwitchError::from_secret_store)
            .map_err(AccountSwitchExecutionError::Plan)?;
        AccountSessionSnapshot::from_cookies(record, cookies)
    };
    let cookies = snapshot.cookies().expect("resolved cookies");
    let session = session_cookie(cookies, alias).map_err(AccountSwitchExecutionError::Plan)?;
    let renewal = session_identity_validator
        .validate_for_switch(alias, snapshot.record(), cookies)
        .await
        .map_err(AccountSwitchExecutionError::Session)?;

    // 核验期间允许其他账号保存；目标会话有变化时不能把未经核验的新值送入浏览器。
    let _guard = lock_switch_commit(commit_lock)?;
    let mut document = store.load().map_err(switch_io_error)?;
    let record = document.accounts.get_mut(alias).ok_or_else(missing)?;
    if !snapshot.matches(record, alias, secret_backend)
        || record.user_id != snapshot.record().user_id
    {
        return Err(AccountSwitchExecutionError::Session(
            AccountSessionError::Session {
                message: "换号期间目标账号已更新，请重试".into(),
            },
        ));
    }
    if let Some((value, expiry)) = renewal {
        let rotated = session != value.expose();
        let mut journal = AccountSecretWriteJournal::default();
        if rotated {
            let replacement = BTreeMap::from([(
                OVERLEAF_SESSION_COOKIE_NAME.to_string(),
                value.into_inner(),
            )]);
            if let Err(error) = write_account_cookie_secrets_tracked(
                record, alias, &replacement, secret_backend, &mut journal,
            ) {
                let error = journal.rollback(secret_backend).err().unwrap_or(error);
                return Err(AccountSwitchExecutionError::Session(error.into()));
            }
            record.cookie_updated_at = Some(unix_seconds());
        }
        let expiry_changed = record.cookie_expiry == snapshot.record().cookie_expiry
            && record.cookie_expiry != Some(expiry as f64);
        if rotated || expiry_changed {
            record.cookie_expiry = Some(expiry as f64);
            journal
                .commit(store, &document, secret_backend, AccountSessionError::from_io)
                .map_err(AccountSwitchExecutionError::Session)?;
        }
    }
    let plan = plan_account_switch(&document, alias, migrate_projects, secret_backend)
        .map_err(AccountSwitchExecutionError::Plan)?;
    Ok((document, plan))
}

impl AccountSwitchError {
    fn from_secret_store(error: AccountSecretStoreError) -> Self {
        match error {
            AccountSecretStoreError::Missing { alias, .. } => Self::MissingSessionCookie { alias },
            AccountSecretStoreError::ReadFailed { alias, category }
            | AccountSecretStoreError::WriteFailed { alias, category } => {
                Self::SecretReadFailed { alias, category }
            }
        }
    }
}

impl AccountSwitchExtensionPlan {
    pub fn redacted_report(&self) -> AccountSwitchPlanReport {
        AccountSwitchPlanReport {
            alias: self.alias.clone(),
            email: self.email.clone(),
            current_before: self.current_before.clone(),
            migrate_projects: self.migrate_projects,
            command_count: self.commands.len(),
            commands: self.commands.iter().map(command_summary).collect(),
        }
    }
}

fn command_summary(command: &ExtensionCommand) -> AccountSwitchCommandSummary {
    let action = command_action(command);
    match command {
        ExtensionCommand::SetCookie { cookie, request_id } => AccountSwitchCommandSummary {
            action,
            request_id: Some(request_id.clone()),
            cookie_name: Some(cookie.name.clone()),
            cookie_present: !cookie.value.trim().is_empty(),
        },
        ExtensionCommand::RefreshTabs { request_id } => AccountSwitchCommandSummary {
            action,
            request_id: Some(request_id.clone()),
            cookie_name: None,
            cookie_present: false,
        },
        ExtensionCommand::GetCookieExpiry { request_id } => AccountSwitchCommandSummary {
            action,
            request_id: Some(request_id.clone()),
            cookie_name: None,
            cookie_present: false,
        },
        ExtensionCommand::GetCookie { name, request_id } => AccountSwitchCommandSummary {
            action,
            request_id: Some(request_id.clone()),
            cookie_name: Some(name.clone()),
            cookie_present: false,
        },
        ExtensionCommand::Ping => AccountSwitchCommandSummary {
            action,
            request_id: None,
            cookie_name: None,
            cookie_present: false,
        },
    }
}

fn command_action(command: &ExtensionCommand) -> &'static str {
    match command {
        ExtensionCommand::GetCookie { .. } => "get_cookie",
        ExtensionCommand::SetCookie { .. } => "set_cookie",
        ExtensionCommand::RefreshTabs { .. } => "refresh_tabs",
        ExtensionCommand::GetCookieExpiry { .. } => "get_cookie_expiry",
        ExtensionCommand::Ping => "ping",
    }
}

fn response_summary(
    action: &'static str,
    response: &ExtensionResponse,
) -> AccountSwitchResponseSummary {
    AccountSwitchResponseSummary {
        action,
        request_id: response.request_id.clone(),
        success: response.success,
        message: response.message.clone(),
        refreshed: response.refreshed,
        expiration_date: response.expiration_date,
    }
}
