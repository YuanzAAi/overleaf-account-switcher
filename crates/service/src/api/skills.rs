use super::config::in_docker;
use super::*;
use std::{
    env,
    process::{Command, Stdio},
};

const INSTALLER_URL: &str =
    "https://raw.githubusercontent.com/YuanzAAi/overleaf-skills/main/install.py";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillAgent {
    Codex,
    Claude,
    Antigravity,
}

impl SkillAgent {
    const ALL: [Self; 3] = [Self::Codex, Self::Claude, Self::Antigravity];

    fn name(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Antigravity => "antigravity",
        }
    }

    fn directory(self, name: &str) -> io::Result<PathBuf> {
        let root = match self {
            Self::Codex => ".codex",
            Self::Claude => ".claude",
            Self::Antigravity => ".gemini/config",
        };
        let mut path = user_home()?;
        for part in Path::new(root).iter().chain(Path::new(name)) {
            path.push(part);
            if path.is_symlink() {
                return Err(io::Error::other("客户端目录指向了其他位置"));
            }
        }
        if in_docker() && !path.is_dir() {
            return Err(io::Error::other("未挂载宿主机目录"));
        }
        Ok(path)
    }

    fn detected(self, skills: &Path, state: &ApiState) -> bool {
        if self == Self::Codex && skills.join(".system/.codex-system-skills.marker").is_file() {
            return true;
        }
        // Compose 可能创建空挂载目录，不能据此判定宿主机已安装客户端。
        if in_docker() {
            if state.docker_uninstalled_skills.contains(&self)
                || env::var("OVERLEAF_SKILL_CLIENTS")
                    .is_ok_and(|clients| clients.split(',').any(|name| name.trim() == self.name()))
            {
                return true;
            }
            return fs::read_dir(skills).is_ok_and(|entries| {
                entries.flatten().any(|entry| {
                    let path = entry.path();
                    !path.is_symlink() && path.join("SKILL.md").is_file()
                })
            });
        }
        let Some(home) = skills.parent() else {
            return false;
        };
        match self {
            Self::Codex => {
                home.join("config.toml").is_file()
                    || home.join("version.json").is_file()
                    || home.join("sessions").is_dir()
            }
            Self::Claude => {
                home.join("settings.json").is_file()
                    || home.join("settings.local.json").is_file()
                    || home.join("projects").is_dir()
                    || home.with_extension("json").is_file()
            }
            Self::Antigravity => {
                home.join("config.json").is_file()
                    || home.join("projects").is_dir()
                    || home.with_file_name("antigravity-cli/settings.json").is_file()
            }
        }
    }

    fn skill_path(self) -> io::Result<PathBuf> {
        let path = self.directory("skills")?.join("overleaf-skills");
        if path.is_symlink()
            || ["SKILL.md", "install.py", "scripts/overleaf_skill.py"]
                .iter()
                .any(|file| path.join(file).is_symlink())
        {
            return Err(io::Error::other("技能目录或文件指向了其他位置"));
        }
        Ok(path)
    }

    fn scripts_owner(self, path: &Path) -> io::Result<Self> {
        let scripts = path.join("scripts");
        if !scripts.is_symlink() {
            return Ok(self);
        }
        // 仅允许共享另一客户端原生目录下的脚本，账号状态仍归当前客户端。
        let source = scripts.canonicalize()?;
        for other in Self::ALL.into_iter().filter(|&other| other != self) {
            if let Ok(other_path) = other.skill_path() {
                let candidate = other_path.join("scripts");
                if !candidate.is_symlink() && candidate.canonicalize().is_ok_and(|p| p == source) {
                    return Ok(other);
                }
            }
        }
        Err(io::Error::other("无法确认共享脚本的来源"))
    }

    fn location(self, state: &ApiState) -> io::Result<(PathBuf, Self)> {
        let path = self.skill_path()?;
        if !path
            .parent()
            .is_some_and(|skills| self.detected(skills, state))
        {
            return Err(io::Error::new(io::ErrorKind::NotFound, "未检测到客户端"));
        }
        let owner = self.scripts_owner(&path)?;
        Ok((path, owner))
    }
}

fn user_home() -> io::Result<PathBuf> {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "未找到用户目录"))
}

fn user_path(path: PathBuf) -> io::Result<PathBuf> {
    let path = if let Ok(tail) = path.strip_prefix("~") {
        user_home()?.join(tail)
    } else {
        path
    };
    if path.is_absolute() {
        Ok(path)
    } else {
        Ok(env::current_dir()?.join(path))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkillInstallation {
    pub agent: SkillAgent,
    pub path: Option<PathBuf>,
    pub installed: bool,
}

fn is_installed(path: &Path) -> bool {
    path.join("SKILL.md").is_file() && path.join("scripts/overleaf_skill.py").is_file()
}

pub(super) fn installations(state: &ApiState) -> Vec<SkillInstallation> {
    SkillAgent::ALL
        .into_iter()
        .filter_map(|agent| {
            let (path, _) = agent.location(state).ok()?;
            Some(SkillInstallation {
                agent,
                installed: is_installed(&path),
                path: Some(path),
            })
        })
        .collect()
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum SkillAction {
    Install,
    Update,
    Uninstall,
}

#[derive(Deserialize)]
struct ManageRequest {
    agent: SkillAgent,
    action: SkillAction,
    task_id: String,
}

pub(super) fn manage_response(state: &mut ApiState, body: &str) -> ApiResponse {
    let request: ManageRequest = match serde_json::from_str(body) {
        Ok(request) => request,
        Err(_) => {
            return json_response(
                400,
                &ApiErrorBody {
                    error: "skills 操作参数不完整".into(),
                },
            )
        }
    };
    let task_id = request.task_id.trim().to_string();
    if task_id.is_empty() {
        return json_response(
            400,
            &ApiErrorBody {
                error: "缺少任务编号".into(),
            },
        );
    }
    let title = match request.action {
        SkillAction::Install => "安装 Overleaf skills",
        SkillAction::Update => "更新 Overleaf skills",
        SkillAction::Uninstall => "卸载 Overleaf skills",
    };
    let owner = match request.agent.location(state) {
        Ok((_, owner)) => owner,
        Err(error) => return json_response(409, &ApiErrorBody { error: error.to_string() }),
    };
    if let Err(response) = start_alias_batch_task(
        state,
        Some(&task_id),
        title,
        &[format!("skills:{}", owner.name())],
    ) {
        return response;
    }
    state.tasks.telemetry.detail(&task_id, "agent", request.agent);
    let id = task_id.clone();
    let job = ApiBackgroundJob::new("skills-manage", move |shared| {
        let result = run_installer(&shared, &id, request.agent, request.action, owner);
        let cancelled = browser_task_cancel_requested(&shared, &id);
        if let Ok(mut state) = shared.lock() {
            // 卸载唯一的 skill 后挂载目录为空，仍允许在当前容器中重新安装。
            if result.is_ok() && in_docker() {
                if matches!(request.action, SkillAction::Uninstall) {
                    state.docker_uninstalled_skills.insert(request.agent);
                } else {
                    state.docker_uninstalled_skills.remove(&request.agent);
                }
            }
            if cancelled {
                let _ = cancel_task_with_registration_release(&mut state, &id, "skills 操作已取消");
                return;
            }
            match result {
                Ok(message) => complete_tracked_task(
                    &mut state,
                    Some(&id),
                    &message,
                    &json!({"agent": request.agent, "status": "completed"}),
                ),
                Err(message) => fail_tracked_task(&mut state, Some(&id), message),
            }
        }
    });
    if let Err(response) = state.enqueue_background_job(job) {
        fail_tracked_task(state, Some(&task_id), "无法启动 skills 操作");
        return response;
    }
    match state.tasks.snapshot(&task_id) {
        Ok(task) => json_response(202, &task),
        Err(error) => task_state_error_response(error),
    }
}

fn run_installer(
    shared: &Arc<StdMutex<ApiState>>,
    task_id: &str,
    agent: SkillAgent,
    action: SkillAction,
    locked_owner: SkillAgent,
) -> Result<String, String> {
    let (path, owner) = {
        let state = shared.lock().map_err(|_| "无法读取客户端状态")?;
        agent.location(&state).map_err(|error| error.to_string())?
    };
    if owner != locked_owner {
        return Err("共享脚本目录已更改，请重试".into());
    }
    if matches!(action, SkillAction::Install) && is_installed(&path) {
        return Ok("skills 已安装".into());
    }
    if matches!(action, SkillAction::Uninstall) && agent == owner {
        for other in SkillAgent::ALL.into_iter().filter(|&other| other != agent) {
            if other.skill_path().is_ok_and(|dir| {
                dir.join("SKILL.md").is_file()
                    && other.scripts_owner(&dir).is_ok_and(|source| source == agent)
            }) {
                return Err(format!("{} 仍在使用这些脚本，无法卸载", other.name()));
            }
        }
    }
    let local = path.join("install.py");
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let installer = if matches!(action, SkillAction::Uninstall) && local.is_file() {
        local
    } else {
        let runtime = build_api_runtime().map_err(|_| "无法启动下载".to_string())?;
        let data = runtime.block_on(async {
            let client = reqwest::Client::builder()
                .user_agent(concat!(
                    "overleaf-account-switcher/",
                    env!("CARGO_PKG_VERSION")
                ))
                .connect_timeout(Duration::from_secs(15))
                .timeout(Duration::from_secs(60))
                .build()
                .map_err(|error| download_error("下载客户端初始化失败", &error))?;
            let response = client.get(INSTALLER_URL).send().await.map_err(|error| {
                download_error("连接安装程序地址失败，请检查网络、代理或证书", &error)
            })?;
            let status = response.status();
            let mut response = response.error_for_status().map_err(|error| {
                download_error(
                    &format!("下载安装程序失败（HTTP {}）", status.as_u16()),
                    &error,
                )
            })?;
            let mut data = Vec::new();
            while let Some(chunk) = response
                .chunk()
                .await
                .map_err(|error| download_error("读取安装程序响应失败", &error))?
            {
                if data.len() + chunk.len() > 1024 * 1024 {
                    return Err("安装程序超过大小限制".to_string());
                }
                data.extend_from_slice(&chunk);
            }
            Ok::<_, String>(data)
        })?;
        let path = directory.path().join("install.py");
        fs::write(&path, data).map_err(|error| error.to_string())?;
        path
    };
    let mut command = Command::new(if cfg!(windows) { "python" } else { "python3" });
    command
        .env_remove("CODEX_HOME")
        .env_remove("CLAUDE_CONFIG_DIR")
        .env("PYTHONUTF8", "1")
        .arg(installer)
        .args(["--agent", agent.name()]);
    match action {
        SkillAction::Update => {
            command.arg("--update");
        }
        SkillAction::Uninstall => {
            command.arg("--uninstall");
        }
        SkillAction::Install => {}
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            format!("无法启动 Python，请确认已安装 Python 3.10 或以上版本：{error}")
        })?;
    // 后台排空管道，防止子进程输出超过系统缓冲区时阻塞在 try_wait 循环。
    let stdout_reader = child.stdout.take().map(|mut pipe| {
        thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = std::io::Read::read_to_end(&mut pipe, &mut buffer);
            buffer
        })
    });
    let stderr_reader = child.stderr.take().map(|mut pipe| {
        thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = std::io::Read::read_to_end(&mut pipe, &mut buffer);
            buffer
        })
    });
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            break status;
        }
        if started.elapsed() > Duration::from_secs(180)
            || browser_task_cancel_requested(shared, task_id)
        {
            let _ = child.kill();
            let _ = child.wait();
            if let Some(handle) = stdout_reader {
                let _ = handle.join();
            }
            if let Some(handle) = stderr_reader {
                let _ = handle.join();
            }
            return Err("skills 操作已取消或超时".into());
        }
        thread::sleep(Duration::from_millis(100));
    };
    let stdout = stdout_reader
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();
    let stderr = stderr_reader
        .and_then(|handle| handle.join().ok())
        .unwrap_or_default();
    if !status.success() {
        return Err(String::from_utf8_lossy(&stderr).trim().to_string());
    }
    let expected = !matches!(action, SkillAction::Uninstall);
    if is_installed(&path) != expected {
        return Err("请检查 skills 安装目录，文件状态与操作结果不符".into());
    }
    Ok(match action {
        SkillAction::Install => "skills 已就绪",
        SkillAction::Update
            if String::from_utf8_lossy(&stdout).trim() == "Overleaf skill is up to date." =>
        {
            "skills 已是最新版本"
        }
        SkillAction::Update => "skills 已更新",
        SkillAction::Uninstall => "skills 已卸载，账号状态和缓存已保留",
    }
    .to_string())
}

fn download_error(stage: &str, error: &dyn std::error::Error) -> String {
    let mut message = format!("{stage}：{error}");
    let mut source = error.source();
    while let Some(cause) = source {
        message.push_str("；原因：");
        message.push_str(&cause.to_string());
        source = cause.source();
    }
    redact_url_credentials(&message)
}

fn redact_url_credentials(message: &str) -> String {
    let mut result = String::with_capacity(message.len());
    let mut remaining = message;
    while let Some(scheme_end) = remaining.find("://") {
        let (prefix, after_scheme) = remaining.split_at(scheme_end + 3);
        result.push_str(prefix);
        let authority_end = after_scheme
            .find(|character: char| {
                matches!(
                    character,
                    '/' | '?' | '#' | ' ' | '\n' | '\r' | ')' | ']' | ','
                )
            })
            .unwrap_or(after_scheme.len());
        let (authority, rest) = after_scheme.split_at(authority_end);
        if let Some(at) = authority.rfind('@') {
            result.push_str("[凭据已隐藏]@");
            result.push_str(&authority[at + 1..]);
        } else {
            result.push_str(authority);
        }
        remaining = rest;
    }
    result.push_str(remaining);
    result
}

fn state_path(agent: SkillAgent) -> io::Result<PathBuf> {
    let dir = match env::var_os("OVERLEAF_SKILL_STATE_DIR").filter(|value| !value.is_empty()) {
        Some(path) => user_path(PathBuf::from(path)),
        None => agent.directory("overleaf-skills"),
    }?;
    Ok(dir.join("state.json"))
}

fn write_state(path: &Path, session: &str, token: &str) -> io::Result<()> {
    // 同一份 JSON 原子替换，不能分别更新 Cookie 与 Git token。
    overleaf_storage::save_json_atomic(path, &json!({ "session": session, "git_token": token }))
}

pub(super) fn finish_switch(
    state: &mut ApiState,
    task_id: Option<&str>,
    report: &crate::AccountSwitchExecutionReport,
) -> serde_json::Value {
    let selection = task_id
        .and_then(|id| state.tasks.snapshot(id).ok())
        .and_then(|task| task.retry_descriptor)
        .map(|retry| retry.payload)
        .unwrap_or_default();
    state.set_browser_account(selection.extension_client.as_ref(), report.plan.email.clone());
    let mut result = serde_json::to_value(report).unwrap_or_default();
    if selection.sync_skills == Some(true) {
        let sync = sync_account(state, &report.plan.alias);
        if let Some(id) = task_id {
            for item in &sync["items"].as_array().cloned().unwrap_or_default() {
                let level = if item["success"] == true {
                    TaskLogLevel::Info
                } else {
                    TaskLogLevel::Warning
                };
                let _ = state.tasks.append_log(
                    id,
                    level,
                    item["message"].as_str().unwrap_or("skills 同步未完成"),
                );
            }
        }
        result["skills_sync"] = sync;
    }
    complete_tracked_task(state, task_id, "无感换号执行完成", &result);
    result
}

fn credentials(
    state: &ApiState,
    document: &AccountsDocument,
    alias: &str,
) -> Result<(String, String), &'static str> {
    let read = |field| {
        account_secret_for_copy_with_backend(document, alias, field, state.secret_backend.as_ref())
    };
    let session = read(AccountSecretField::Cookie).map_err(|_| "缺少可读取的 Cookie")?;
    let token = read(AccountSecretField::GitToken).map_err(|_| "缺少可读取的 Git token")?;
    if session.trim().is_empty() || token.trim().is_empty() {
        return Err("Cookie 或 Git token 为空");
    }
    Ok((session, token))
}

pub(super) struct SkillSession {
    alias: String,
    session: SecretText,
    token: SecretText,
}

impl SkillSession {
    pub(super) fn capture(
        state: &ApiState,
        document: &AccountsDocument,
        aliases: &[String],
    ) -> Option<Self> {
        let [alias] = aliases else { return None };
        let (session, token) = credentials(state, document, alias).ok()?;
        Some(Self {
            alias: alias.clone(),
            session: SecretText::new(session),
            token: SecretText::new(token),
        })
    }

    pub(super) fn refresh(
        self,
        state: &mut ApiState,
        task_id: Option<&str>,
        report: &CredentialBatchReport,
    ) {
        let [item] = report.items.as_slice() else {
            return;
        };
        if item.status != CredentialBatchItemStatus::Updated || item.alias != self.alias {
            return;
        }
        let Ok(document) = load_accounts(state) else {
            return;
        };
        let Ok((session, token)) = credentials(state, &document, &self.alias) else {
            return;
        };
        if session == self.session.expose() || token != self.token.expose() {
            return;
        }
        // 与换号共用 API 状态锁。仅续写仍绑定原凭据对的安装，不创建新绑定。
        let mut visited = BTreeSet::new();
        for install in installations(state).into_iter().filter(|item| item.installed) {
            let Ok(path) = state_path(install.agent) else {
                continue;
            };
            if !visited.insert(path.clone()) || path.is_symlink() || !path.is_file() {
                continue;
            }
            let Some(mut saved) = fs::read(&path)
                .ok()
                .and_then(|data| serde_json::from_slice::<serde_json::Value>(&data).ok())
            else {
                continue;
            };
            if saved["session"].as_str() != Some(self.session.expose())
                || saved["git_token"].as_str() != Some(self.token.expose())
            {
                continue;
            }
            saved["session"] = json!(session);
            if overleaf_storage::save_json_atomic(&path, &saved).is_err() {
                append_optional_task_log(
                    state,
                    task_id,
                    TaskLogLevel::Warning,
                    format!("{} skills 登录状态未更新", install.agent.name()),
                );
            }
        }
    }
}

fn sync_account(state: &ApiState, alias: &str) -> serde_json::Value {
    let result = load_accounts(state)
        .map_err(|_| "无法读取账号库")
        .and_then(|document| credentials(state, &document, alias));
    let mut items = Vec::new();
    match result {
        Ok((session, token)) => {
            for install in installations(state).into_iter().filter(|item| item.installed) {
                let saved = state_path(install.agent)
                    .and_then(|path| write_state(&path, &session, &token));
                let message = match &saved {
                    Ok(()) => format!("{} skills 账号已同步", install.agent.name()),
                    Err(error) => format!("{} skills 账号未同步：{error}", install.agent.name()),
                };
                items.push(json!({"agent": install.agent, "success": saved.is_ok(), "message": message}));
            }
            if items.is_empty() { items.push(json!({"success": false, "message": "未安装 Overleaf skills，账号未同步"})); }
        }
        Err(message) => items.push(json!({"success": false, "message": format!("skills 账号未同步：{message}；原有账号状态已保留")})),
    }
    json!({"failed_count": items.iter().filter(|item| item["success"] != true).count(), "items": items})
}
