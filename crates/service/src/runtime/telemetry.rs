use super::tasks::{ServiceTaskPhase, TaskFailureKind, TaskOperationKind, TaskSnapshot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

const INGEST: &str = "https://us.i.posthog.com/batch/";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Choice {
    Disabled,
    Enabled(Uuid),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Reporter(Option<mpsc::Sender<Value>>);

impl Reporter {
    pub(crate) fn active(&self) -> bool {
        self.0.as_ref().is_some_and(|sender| !sender.is_closed())
    }

    pub(crate) fn capture(&self, name: &'static str, properties: Value) -> bool {
        let Some(sender) = &self.0 else { return false };
        let timestamp: chrono::DateTime<chrono::Utc> = SystemTime::now().into();
        sender.try_send(json!({
            "event": name,
            "properties": properties,
            "timestamp": timestamp.to_rfc3339(),
        })).is_ok()
    }
}

#[derive(Debug, Default)]
pub(crate) struct Telemetry {
    choice: Option<bool>,
    reporter: Reporter,
    // 结束本次授权时立即中止发送，不等批次排空；在途任务拿到的旧句柄随之失效。
    _stop: Option<oneshot::Sender<()>>,
    tasks: HashMap<String, TaskUsage>,
}

#[derive(Debug)]
struct TaskUsage {
    started: Instant,
    properties: Value,
}

impl Telemetry {
    pub(crate) fn new(choice: Option<Choice>) -> Self {
        let mut this = Self::default();
        let Some(Choice::Enabled(id)) = choice else {
            this.choice = choice.map(|_| false);
            return this;
        };
        this.choice = Some(true);
        let Some(token) = project_token() else { return this };
        let (tx, rx) = mpsc::channel(256);
        let (stop, stopped) = oneshot::channel();
        let worker = std::thread::Builder::new()
            .name("usage".into())
            .spawn(move || {
                let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return };
                runtime.block_on(async {
                    let send = std::pin::pin!(send_batches(rx, id, token));
                    let _ = futures_util::future::select(stopped, send).await;
                });
            });
        if worker.is_ok() {
            this.reporter = Reporter(Some(tx));
            this._stop = Some(stop);
        }
        this
    }

    pub(crate) fn status(&self) -> &'static str {
        if project_token().is_none() {
            return "unavailable";
        }
        match self.choice {
            None => "pending",
            Some(true) => "enabled",
            Some(false) => "disabled",
        }
    }

    pub(crate) fn reporter(&self) -> Reporter {
        self.reporter.clone()
    }

    pub(crate) fn start(&mut self, task: &TaskSnapshot) {
        if !self.reporter.active() {
            return;
        }
        let properties = json!({
            "operation": operation(task),
        });
        self.reporter.capture("task_started", properties.clone());
        self.tasks.insert(task.task_id.clone(), TaskUsage {
            started: Instant::now(),
            properties,
        });
    }

    pub(crate) fn detail(&mut self, id: &str, field: &'static str, value: impl Serialize) {
        if let Some(task) = self.tasks.get_mut(id) {
            task.properties[field] = json!(value);
        }
    }

    pub(crate) fn finish(&mut self, task: &TaskSnapshot) {
        // 任务编号只在内存中配对。未授权期间开始的任务及重复的终态均不补报。
        let Some(TaskUsage { started, mut properties }) = self.tasks.remove(&task.task_id) else {
            return;
        };
        let operation = operation(task);
        properties["outcome"] = json!(task.phase);
        properties["duration_ms"] = json!(started.elapsed().as_millis() as u64);
        properties["batch_size"] = json!(task.locked_aliases.len());
        properties["interaction_required"] = json!(!task.submitted_inputs.is_empty());
        properties["retry"] = json!(task.retry_of.is_some());
        if let Some(kind) = task.failure_kind {
            properties["failure_kind"] = json!(kind);
        }
        if let Some(step) = task.progress.as_ref().filter(|_| {
            task.operation_kind == Some(TaskOperationKind::AccountRegistration)
        }) {
            properties["step"] = json!(step.current);
        }
        if let Some(result) = &task.result {
            for field in ["failed_count", "refreshed_count", "updated_count", "imported_count"] {
                if let Some(count) = result[field].as_u64() {
                    properties[field] = json!(count);
                }
            }
            if let Some(items) = result["items"].as_array() {
                properties["batch_size"] = json!(items.len());
                if let Some(skipped) = result["skipped_count"].as_u64()
                    .or_else(|| result["skipped_duplicate_email_count"].as_u64())
                {
                    properties["skipped_count"] = json!(skipped);
                    if task.phase == ServiceTaskPhase::Completed && skipped > 0 && skipped == items.len() as u64 {
                        properties["outcome"] = json!("skipped");
                    }
                }
            }
            if let Some(items) = result["skills_sync"]["items"].as_array() {
                properties["skills_synced"] = json!(items.iter().filter(|i| i["success"] == true).count());
                properties["skills_failed"] = json!(items.iter().filter(|i| i["success"] == false).count());
            }
        }
        if let Some(migrate) = task.retry_descriptor.as_ref().and_then(|r| r.payload.migrate_projects) {
            properties["migration"] = json!(migrate);
        }
        if matches!(task.failure_kind, Some(TaskFailureKind::PageChanged | TaskFailureKind::Fatal | TaskFailureKind::Retryable)) {
            let kind = properties["failure_kind"].as_str().unwrap_or("failure");
            self.reporter.exception(operation, kind);
        }
        self.reporter.capture("task_finished", properties);
    }
}

impl Reporter {
    pub(crate) fn exception(&self, operation: &'static str, category: &str) -> bool {
        self.capture("$exception", json!({
            "$exception_fingerprint": format!("{operation}:{category}"),
            "$exception_list": [{"type": category, "value": operation,
                "mechanism": {"handled": true, "type": "generic", "synthetic": true}}],
            "operation": operation,
            "failure_kind": category,
        }))
    }
}

fn operation(task: &TaskSnapshot) -> &'static str {
    match task.operation_kind {
        None | Some(TaskOperationKind::Generic) => match task.name.as_str() {
            "管理账号项目" => "projects",
            "检查账号试用资格" => "trial_eligibility",
            "刷新账号订阅状态" => "subscription_refresh",
            "安装 Overleaf skills" => "skills_install",
            "更新 Overleaf skills" => "skills_update",
            "卸载 Overleaf skills" => "skills_uninstall",
            _ => "other",
        },
        Some(kind) => kind.as_str(),
    }
}

fn project_token() -> Option<&'static str> {
    option_env!("MOGA_POSTHOG_TOKEN").map(str::trim).filter(|token| token.starts_with("phc_"))
}

async fn send_batches(mut rx: mpsc::Receiver<Value>, id: Uuid, token: &'static str) {
    let Ok(client) = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build() else { return };
    let deployment = if std::env::var("OVERLEAF_SWITCHER_DEPLOYMENT").as_deref() == Ok("docker") { "docker" } else { "native" };
    let build = option_env!("MOGA_BUILD_ID").and_then(|v| v.get(..8)).unwrap_or("local");
    while let Some(first) = rx.recv().await {
        let mut batch = vec![first];
        tokio::time::sleep(Duration::from_millis(250)).await;
        while batch.len() < 32 {
            let Ok(event) = rx.try_recv() else { break };
            batch.push(event);
        }
        for event in &mut batch {
            let p = &mut event["properties"];
            p["distinct_id"] = json!(id);
            p["$process_person_profile"] = json!(false);
            p["$geoip_disable"] = json!(true);
            p["version"] = json!(env!("CARGO_PKG_VERSION"));
            p["build"] = json!(build);
            p["platform"] = json!(std::env::consts::OS);
            p["arch"] = json!(std::env::consts::ARCH);
            p["deployment"] = json!(deployment);
        }
        let _ = client.post(INGEST).json(&json!({"api_key": token, "batch": batch})).send().await;
    }
}
