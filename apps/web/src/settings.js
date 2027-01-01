import {
  closeConfirmDialog,
  recordClientRuntimeError,
  recordClientRuntimeInfo,
  reportUiOperationFailure,
  reportUiOperationStart,
  reportUiOperationSuccess,
  setTransientUiStatus,
  showConfirmDialog,
  showToast,
} from "./feedback.js";
import {
  ONBOARDING_STORAGE_KEY,
  PROFILE_STORAGE_KEY,
  endpoints,
  state,
} from "./state.js";
import { agentNames, escapeAttr, escapeHtml, statusText, writeClipboard } from "./format.js";

import { fetchJson, reportUsage, request } from "./http.js";
import { checkServiceHealth, postJson, refresh, refreshBrowserTarget } from "./sync.js";
import {
  browserProfileDiscoverySupported,
  renderAccountCapabilityControls,
  renderAccountCredentialCapabilityControls,
  renderAccountIoCapabilityControls,
  renderAccountPasswordCapabilityControls,
  renderAccountRemovalCapabilityControls,
  renderAccountSwitchCapabilityControls,
  renderAddressCapabilityControls,
  renderBrowserProfileCapabilityControls,
  renderCardCapabilityControls,
  renderRegistrationCapabilityOptions,
  renderRuntimeCapabilityControls,
  renderServiceApiRoutes,
  renderTaskListCapabilityControls,
  runtimeCleanupActions,
  runtimeDiagnosticActions,
  tempProfilePreviewSupported,
} from "./capabilities.js";
import { desktopBridgeStatus, taskBrowserUrl } from "./bridge.js";
import { renderSkills } from "./skills.js";
import { applyRuntimeLogCollapsed, nonNegativeCount } from "./tasks/list.js";

let usageActive = false;
let bridgeReported = false;
let savingTelemetry = false;

export function renderTelemetry(config) {
  if (savingTelemetry) return;
  const status = config.telemetry;
  const available = ["enabled", "disabled", "pending"].includes(status);
  const enabled = status === "enabled";
  const choice = document.getElementById("telemetry-choice");
  document.getElementById("telemetry-card").hidden = !available;
  document.getElementById("app-update-card").classList.toggle("settings-card-wide", !available);
  document.getElementById("telemetry-status").textContent = enabled ? "已开启" : "已关闭";
  document.getElementById("telemetry-toggle").textContent = enabled ? "关闭遥测" : "开启遥测";
  document.getElementById("telemetry-feedback").hidden = !enabled;
  if (!enabled) document.getElementById("usage-feedback").close();
  if (status === "pending") {
    if (!choice.open) choice.showModal();
  } else if (choice.open) {
    choice.close();
    renderOnboarding(config);
  }
  const connected = enabled && config.extension_bridge_connected;
  if (enabled && !usageActive) reportUsage("workspace_opened");
  else if (connected && !bridgeReported) reportUsage("extension_connected");
  usageActive = enabled;
  bridgeReported = connected;
}

async function saveTelemetry(enabled) {
  if (savingTelemetry) return;
  savingTelemetry = true;
  const initial = state.config.telemetry === "pending";
  const error = document.getElementById("telemetry-error");
  const buttons = document.querySelectorAll("#telemetry-choice button, #telemetry-toggle");
  buttons.forEach((button) => { button.disabled = true; });
  error.hidden = true;
  try {
    const result = await request(endpoints.telemetry, {
      method: "POST", payload: { enabled, initial }, timeoutMs: 5000,
    });
    state.config.telemetry = result.telemetry;
    if (result.saved === false) {
      showToast({ tone: "warning", title: "本次运行已关闭遥测，设置未保存。请检查数据目录权限。" });
    }
  } catch {
    const message = "遥测设置未能保存，请检查本地服务和数据目录权限。";
    if (initial) {
      error.textContent = message;
      error.hidden = false;
    } else {
      showToast({ tone: "error", title: message });
    }
  } finally {
    savingTelemetry = false;
    buttons.forEach((button) => { button.disabled = false; });
    renderTelemetry(state.config);
  }
}

export function setupTelemetry() {
  const choice = document.getElementById("telemetry-choice");
  choice.addEventListener("cancel", (event) => event.preventDefault());
  document.getElementById("telemetry-accept").addEventListener("click", () => saveTelemetry(true));
  document.getElementById("telemetry-decline").addEventListener("click", () => saveTelemetry(false));
  document.getElementById("telemetry-toggle").addEventListener("click", () => saveTelemetry(state.config.telemetry !== "enabled"));
  const detail = document.getElementById("telemetry-detail");
  detail.textContent = [...choice.querySelectorAll("p:not([role])")].map((p) => p.textContent).join("");
  document.getElementById("telemetry-info").addEventListener("click", ({ currentTarget }) => {
    detail.hidden = !detail.hidden;
    currentTarget.setAttribute("aria-expanded", String(!detail.hidden));
    currentTarget.textContent = detail.hidden ? "查看说明" : "收起说明";
  });
  const feedback = document.getElementById("usage-feedback");
  const openFeedback = document.getElementById("telemetry-feedback");
  const form = feedback.querySelector("form");
  const { topic, description } = form.elements;
  const cancel = document.getElementById("feedback-cancel");
  const submit = form.querySelector('[type="submit"]');
  const label = document.getElementById("feedback-label");
  const count = document.getElementById("feedback-count");
  const error = document.getElementById("feedback-error");
  const controls = [openFeedback, topic, description, cancel];

  function syncFeedbackForm(clearError = true) {
    const required = topic.value === "other";
    description.required = required;
    label.textContent = required ? "具体说明（必填）" : "具体说明（选填）";
    count.textContent = `${description.value.length} / ${description.maxLength}`;
    submit.disabled = cancel.disabled || !topic.value || (required && !description.value.trim());
    if (clearError) {
      error.hidden = true;
      error.textContent = "";
      description.removeAttribute("aria-invalid");
    }
  }

  openFeedback.addEventListener("click", () => {
    const config = state.config;
    if (!config) return;
    document.getElementById("usage-preview").textContent =
      `随反馈发送：MOGA ${config.app_version}、系统与构建信息、随机安装标识、` +
      `浏览器自动化${config.browser_automation_configured ? "可用" : "不可用"}、扩展连接状态。不附带日志。`;
    syncFeedbackForm();
    feedback.showModal();
  });
  cancel.addEventListener("click", () => feedback.close());
  feedback.addEventListener("cancel", (event) => {
    if (cancel.disabled) event.preventDefault();
  });
  feedback.addEventListener("close", () => {
    form.reset();
    syncFeedbackForm();
  });
  form.addEventListener("input", () => syncFeedbackForm());
  form.addEventListener("change", () => syncFeedbackForm());
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (cancel.disabled || submit.disabled) return;
    const payload = { event: "feedback", topic: topic.value };
    const text = description.value.trim();
    if (text) payload.description = text;
    controls.forEach((control) => { control.disabled = true; });
    submit.disabled = true;
    error.hidden = true;
    error.textContent = "";
    description.removeAttribute("aria-invalid");
    try {
      const result = await request(endpoints.usage, { method: "POST", payload, timeoutMs: 5000 });
      if (!result.queued) throw new Error();
      feedback.close();
      showToast({ tone: "success", title: "反馈已加入发送队列" });
    } catch (cause) {
      error.textContent = cause.status === 400 || cause.status === 409 ? cause.message : "反馈未提交，请稍后重试";
      error.hidden = false;
      if (cause.status === 400) description.setAttribute("aria-invalid", "true");
    } finally {
      controls.forEach((control) => { control.disabled = false; });
      syncFeedbackForm(false);
    }
  });
}

export function extensionBridgeStatus(config = state.config) {
  const configured = Boolean(config && config.extension_bridge_configured);
  const connected = configured && Boolean(config.extension_bridge_connected);
  const clients = Number((config && config.extension_bridge_client_count) || 0);
  if (state.serviceHealth === "unavailable") {
    return { configured, connected: false, clients: 0, label: "等待服务连接",
      detail: "本地服务未响应。", tone: "waiting" };
  }
  if (!configured) {
    return {
      configured,
      connected: false,
      clients: 0,
      label: "扩展桥未配置",
      detail: "账号列表、导入导出和只读状态仍可用；无感换号和当前浏览器账号检测需要 Chrome 扩展桥。",
      tone: "missing",
    };
  }
  if (targetUnavailable()) {
    return {
      configured,
      connected: false,
      clients,
      label: "扩展桥未连接",
      detail: "请在所选 Chrome 档案中启用扩展，或重新选择档案。",
      tone: "offline",
    };
  }
  if (!connected) {
    return {
      configured,
      connected: false,
      clients,
      label: "扩展桥等待连接",
      detail: "请在 Chrome 中加载扩展，然后重新检测连接。",
      tone: "waiting",
    };
  }
  return {
    configured,
    connected,
    clients,
    label: "扩展桥已连接",
    detail: "浏览器连接已就绪。",
    tone: "present",
  };
}

export function extensionBridgeConnected(config = state.config) {
  return extensionBridgeStatus(config).connected;
}

export function renderExtensionStatus(config = state.config) {
  const status = extensionBridgeStatus(config);
  document.querySelectorAll("[data-extension-status]").forEach((element) => {
    element.textContent = state.serviceHealth === "unavailable" ? "待确认" : status.connected ? "已连接" : "等待连接";
  });
  const topbarStatus = document.getElementById("extension-bridge-status");
  if (topbarStatus) {
    const [toneClass, ledClass] = {
      present: ["ui-tag-green", "on"],
      waiting: ["ui-tag-orange", "warn"],
      offline: ["", "offline"],
    }[status.tone] || ["ui-tag-red", "off"];
    topbarStatus.className = `ui-tag ${toneClass}`;
    topbarStatus.innerHTML = `<span class="status-led ${ledClass}" aria-hidden="true"></span>${escapeHtml(status.label)}`;
    topbarStatus.title = status.detail;
  }
  const banner = document.getElementById("extension-status-banner");
  if (!banner) return;
  banner.className = `extension-status-card ${status.tone}`;
  banner.innerHTML = `
    <div>
      <strong>${escapeHtml(status.label)}</strong>
      <span>${escapeHtml(status.detail)}</span>
    </div>
    <button class="inline-action" type="button" data-open-onboarding>安装引导</button>
  `;
}

export function renderOnboarding(config = state.config) {
  if (config?.telemetry === "pending") return;
  const modal = document.getElementById("onboarding-modal");
  const statusBox = document.getElementById("onboarding-status");
  if (!modal || !statusBox) return;
  renderExtensionDirectory(config);
  const wasHidden = modal.hidden;
  const status = extensionBridgeStatus(config);
  statusBox.className = `extension-status-card ${status.tone}`;
  statusBox.innerHTML = onboardingStatusMarkup(config, status);
  const shouldShow =
    !modal.hidden || (!state.onboardingDismissedForSession && !onboardingPermanentlyDismissed());
  modal.hidden = !shouldShow;
  if (shouldShow && wasHidden) {
    resetOnboardingScroll();
  }
}

export function showOnboarding() {
  state.onboardingDismissedForSession = false;
  renderExtensionDirectory(state.config);
  const modal = document.getElementById("onboarding-modal");
  if (modal) modal.hidden = false;
  const statusBox = document.getElementById("onboarding-status");
  if (statusBox) {
    const status = extensionBridgeStatus(state.config);
    statusBox.className = `extension-status-card ${status.tone}`;
    statusBox.innerHTML = onboardingStatusMarkup(state.config, status);
  }
  resetOnboardingScroll();
}

export function resetOnboardingScroll() {
  window.requestAnimationFrame(() => {
    const grid = document.querySelector(".onboarding-grid");
    if (grid) {
      grid.scrollTop = 0;
      grid.scrollLeft = 0;
    }
  });
}

export function onboardingStatusMarkup(config, status = extensionBridgeStatus(config)) {
  const configured = Boolean(config && config.extension_bridge_configured);
  const connected = status.connected;
  const checks = [
    {
      label: "服务配置",
      value: configured ? "已启用" : "未配置",
      ok: configured,
    },
    {
      label: "扩展连接",
      value: connected ? "已连接" : "等待连接",
      ok: connected,
    },
    ...(config?.skills || []).map(({ agent, installed }) => ({
      label: `${agentNames[agent] || agent} skills`, value: installed ? "已安装" : "未安装", ok: installed,
    })),
  ];
  return `
    <div class="extension-status-copy">
      <strong>${escapeHtml(status.label)}</strong>
      <span>${escapeHtml(status.detail)}</span>
    </div>
    <div class="extension-check-grid" aria-label="扩展连接检查">
      ${checks
        .map(
          (check) => `
        <span class="extension-check ${check.ok ? "ok" : "pending"}">
          <span>${escapeHtml(check.label)}</span>
          <strong>${escapeHtml(check.value)}</strong>
        </span>
      `,
        )
        .join("")}
    </div>
  `;
}

export function dismissOnboardingForSession() {
  state.onboardingDismissedForSession = true;
  const modal = document.getElementById("onboarding-modal");
  if (modal) modal.hidden = true;
}

export function dismissOnboardingPermanently() {
  setOnboardingDismissed(true);
  dismissOnboardingForSession();
  showToast({
    tone: "success",
    title: "已隐藏首次引导",
    message: "扩展状态仍会在账号管理和设置运行里显示。",
  });
}

export function resetOnboardingGuide() {
  setOnboardingDismissed(false);
  state.onboardingDismissedForSession = false;
  const status = document.getElementById("runtime-action-status");
  if (status) status.textContent = "扩展引导已重置";
  showOnboarding();
  showToast({
    tone: "success",
    title: "扩展引导已重置",
    message: "首次连接弹层已重新打开。",
  });
}

export function onboardingPermanentlyDismissed() {
  try {
    return window.localStorage.getItem(ONBOARDING_STORAGE_KEY) === "true";
  } catch (_error) {
    return false;
  }
}

export function setOnboardingDismissed(value) {
  try {
    if (value) {
      window.localStorage.setItem(ONBOARDING_STORAGE_KEY, "true");
    } else {
      window.localStorage.removeItem(ONBOARDING_STORAGE_KEY);
    }
  } catch (_error) {}
}

export async function copyExtensionDirectory() {
  const button = document.getElementById("onboarding-copy-path");
  const extensionDir = extensionDirectory();
  if (button) button.textContent = "复制中";
  recordClientRuntimeInfo({
    scope: "复制扩展目录",
    route: "clipboard",
    message: "正在复制扩展目录。",
  });
  try {
    if (!extensionDir) throw new Error("扩展目录尚未读取，请先检查本地服务连接");
    await writeClipboard(extensionDir);
    if (button) button.textContent = "已复制";
    recordClientRuntimeInfo({
      scope: "复制扩展目录",
      route: "clipboard",
      message: "扩展目录已复制。",
    });
    showToast({
      tone: "success",
      title: "扩展目录已复制",
      message: "可返回扩展管理页加载本地扩展。",
    });
  } catch (error) {
    if (button) {
      button.textContent = "复制失败";
    }
    recordClientRuntimeError({ scope: "复制扩展目录", route: "clipboard", error });
    showToast({
      tone: "error",
      title: "复制扩展目录失败",
      message: "详细原因已写入运行日志。",
    });
  } finally {
    window.setTimeout(() => {
      if (button) button.textContent = "复制扩展目录";
    }, 1600);
  }
}

export async function openChromeExtensionsPage() {
  const desktopOpen = window.__OVERLEAF_DESKTOP__ && window.__OVERLEAF_DESKTOP__.openChromeExtensions;
  const profile = typeof desktopOpen === "function" ? selectedChromeProfile() : null;
  try {
    if (typeof desktopOpen === "function") {
      await desktopOpen(profile?.name || null);
    } else {
      await writeClipboard("chrome://extensions/");
      showToast({ tone: "success", title: "已复制扩展页地址", message: "请粘贴到 Chrome 地址栏并回车。" });
      return;
    }
    showToast({
      tone: "success",
      title: "已打开扩展管理页",
      message: profile ? `目标档案：${profile.display_name || profile.name}` : "",
    });
  } catch (error) {
    recordClientRuntimeError({ scope: "打开扩展管理页", route: "chrome://extensions/", error });
    showToast({
      tone: "error",
      title: "请在 Chrome 地址栏输入 chrome://extensions/",
    });
  }
}

export async function checkExtensionConnection() {
  const button = document.getElementById("onboarding-check-connection");
  if (button) {
    button.disabled = true;
    button.textContent = "检测中";
  }
  recordClientRuntimeInfo({
    scope: "检测扩展连接",
    route: "/config",
    message: "已开始刷新扩展桥连接状态。",
  });
  try {
    await refresh();
    const status = extensionBridgeStatus(state.config);
    recordClientRuntimeInfo({
      scope: "检测扩展连接",
      route: "/config",
      message: status.connected ? "扩展桥连接检测完成。" : "扩展桥连接检测完成，仍在等待客户端。",
    });
    showToast({
      tone: status.connected ? "success" : "warning",
      title: status.connected ? "扩展桥已连接" : "扩展桥仍在等待连接",
      message: status.detail,
    });
  } catch (error) {
    reportUiOperationFailure({
      status: null,
      shortMessage: "检测失败，请查看日志",
      title: "扩展连接检测失败",
      scope: "检测扩展连接",
      route: "/config",
      error,
    });
  } finally {
    if (button) {
      button.disabled = false;
      button.textContent = "检测扩展连接";
    }
  }
}

export function renderConfig(config) {
  const taskBrowser = document.getElementById("task-browser-open");
  if (taskBrowser) {
    const url = taskBrowserUrl(config);
    taskBrowser.hidden = !url;
    if (url) taskBrowser.href = url;
    else taskBrowser.removeAttribute("href");
  }
  applyDefaultExportDir(config);
  renderBrowserProxyPolicy(config && config.browser_proxy_policy);
  renderAppVersion(config);
  renderExtensionDirectory(config);
  renderSecretStorageFields(config && config.secret_storage);
  renderRegistrationCapabilityOptions(config && config.api_capabilities);
  renderAccountCapabilityControls(config && config.api_capabilities);
  renderAccountSwitchCapabilityControls(config && config.api_capabilities);
  renderAccountRemovalCapabilityControls(config && config.api_capabilities);
  renderAccountCredentialCapabilityControls(config && config.api_capabilities);
  renderAccountPasswordCapabilityControls(config && config.api_capabilities);
  renderAccountIoCapabilityControls(config && config.api_capabilities);
  renderBrowserProfileCapabilityControls(config && config.api_capabilities);
  renderRuntimeCapabilityControls(config && config.api_capabilities);
  renderTaskListCapabilityControls(config && config.api_capabilities);
  renderCardCapabilityControls(config && config.api_capabilities);
  renderAddressCapabilityControls(config && config.api_capabilities);
  renderServiceApiRoutes(config && config.api_capabilities);
  renderRuntimeHealthStrip(config);
  renderSkills(config);

  const groups = [
    { title: "本地数据", rows: [["工作区", config.workspace_dir], ["数据目录", config.data_dir]] },
    { title: "存储与浏览器", rows: [
      ["密钥存储", config.secret_storage?.encrypted ? "已加密" : "未启用加密"],
      ["本地数据", config.storage_status?.data_dir_exists ? "已就绪" : "尚未创建"],
      ["浏览器自动化", config.browser_automation_configured ? "已就绪" : "不可用"],
      ["扩展桥", extensionBridgeStatus(config).connected ? "已连接" : "等待连接", "data-extension-status"],
    ] },
    { title: "服务", rows: [
      ["本地服务", serviceHealthInfo().label, "data-service-health"],
      ["运行环境", desktopBridgeStatus().openDialog ? "桌面端" : "WebUI"],
    ] },
  ];

  document.getElementById("config-list").innerHTML = groups
    .map(
      (group) => `
      <div class="config-group">
        <div class="config-group-head">
          <strong>${escapeHtml(group.title)}</strong>
        </div>
        <div class="config-group-body">
          ${group.rows
            .map(
              ([label, value, attribute = ""]) => `
            <div class="config-row">
              <dt>${escapeHtml(label)}</dt>
              <dd ${attribute}>${escapeHtml(value || "-")}</dd>
            </div>
          `,
            )
            .join("")}
        </div>
      </div>
    `,
    )
    .join("");
}

export function renderAppVersion(config = state.config) {
  const version = typeof (config && config.app_version) === "string" ? config.app_version.trim() : "";
  if (!version) return;
  const label = version.startsWith("v") ? version : `v${version}`;
  document.querySelectorAll(".app-version").forEach((element) => {
    element.textContent = label;
    element.title = `当前版本 ${label}`;
  });
}

export function extensionDirectory(config = state.config) {
  return typeof config?.extension_dir === "string" ? config.extension_dir.trim() : "";
}

export function renderExtensionDirectory(config = state.config) {
  const element = document.getElementById("onboarding-extension-dir");
  if (!element) return;
  const docker = config?.deployment === "docker";
  document.getElementById("onboarding-open-extensions").textContent =
    window.__OVERLEAF_DESKTOP__?.openChromeExtensions ? "打开扩展管理页" : "复制扩展页地址";
  element.closest(".extension-path-card").hidden = docker;
  document.getElementById("onboarding-copy-path").hidden = docker;
  document.getElementById("onboarding-download").hidden = !docker;
  if (docker) {
    document.getElementById("onboarding-load-hint").textContent =
      "下载并解压，加载 chrome_extension 目录。更新时覆盖原目录，再点“重新加载”。";
    return;
  }
  const extensionDir = extensionDirectory(config);
  element.textContent = extensionDir || "等待服务读取";
  element.title = extensionDir;
  document.getElementById("onboarding-copy-path").disabled = !extensionDir;
}

export function serviceHealthInfo() {
  if (state.serviceHealth === "ok") return { tone: "ready", label: "已就绪" };
  if (state.serviceHealth === "unavailable") return { tone: "danger", label: "无响应" };
  return { tone: "warning", label: "待检测" };
}

export function renderRuntimeHealthStrip(config) {
  const container = document.getElementById("runtime-health-strip");
  if (!container) return;
  if (!config) {
    container.innerHTML = `
      <div class="runtime-health-item warning">
        <span>运行态</span>
        <strong>等待配置</strong>
        <em>正在读取本地 service 配置</em>
      </div>
    `;
    return;
  }

  const bridge = extensionBridgeStatus(config);
  const bridgeTone = bridge.connected ? "ready" : bridge.configured ? "warning" : "danger";
  const client = selectedExtensionClient();
  const profileTone = client ? "ready" : "warning";
  const profileLabel = client ? clientLabel(client) : profilePlaceholder();
  const profileDetail = client ? state.browserCurrentAccount?.saved_alias || "" : "";
  const secretStorage = config.secret_storage || {};
  const secretTone = secretStorage.encrypted ? "ready" : "warning";
  const secretLabel = secretStorage.encrypted ? "已加密" : "安全存储未启用";
  const artifactItems =
    state.runtimeArtifacts && Array.isArray(state.runtimeArtifacts.items)
      ? state.runtimeArtifacts.items.length
      : null;
  const artifactBytes = state.runtimeArtifacts ? Number(state.runtimeArtifacts.total_bytes || 0) : 0;
  const tempPreview = state.tempProfilesPreview;
  const tempCount = tempPreview ? Number(tempPreview.candidate_count || 0) : null;
  const cleanupLabel = artifactItems === null ? "待扫描" : `${artifactItems} 项`;
  const cleanupDetail =
    artifactItems === null
      ? `临时档案 ${tempCount === null ? "待预览" : `${tempCount} 个候选`}`
      : `${byteCountText(artifactBytes)} · 临时档案 ${tempCount === null ? "待预览" : `${tempCount} 个候选`}`;

  const service = serviceHealthInfo();
  const items = [
    [service.tone, "本地服务", service.label, ""],
    [bridgeTone, "扩展桥", bridge.connected ? "已连接" : "等待连接", ""],
    [profileTone, "Chrome 档案", profileLabel, profileDetail],
    [secretTone, "密钥存储", secretLabel, ""],
    [artifactItems === null ? "warning" : "ready", "文件清理", cleanupLabel, cleanupDetail],
  ];

  container.innerHTML = items
    .map(([tone, label, value, detail]) => runtimeHealthItemMarkup(tone, label, value, detail))
    .join("");
}

export function runtimeHealthItemMarkup(tone, label, value, detail) {
  return `
    <div class="runtime-health-item ${escapeAttr(tone || "info")}" title="${escapeAttr([value, detail].filter(Boolean).join(" · "))}">
      <span>${escapeHtml(label || "-")}</span>
      <strong>${escapeHtml(value || "-")}</strong>
      ${detail ? `<em>${escapeHtml(detail)}</em>` : ""}
    </div>
  `;
}

export function applyDefaultExportDir(config) {
  const input = document.getElementById("export-output-dir");
  const value = config && config.default_export_dir;
  if (!input || input.value.trim() || typeof value !== "string" || !value.trim()) return;
  input.value = value;
}

export function renderBrowserProxyPolicy(policy) {
  const mode = document.getElementById("browser-proxy-mode");
  const server = document.getElementById("browser-proxy-server");
  if (!mode || !server) return;
  const nextMode = policy && typeof policy.mode === "string" ? policy.mode : "auto";
  mode.value = ["auto", "inherit_system", "direct", "custom"].includes(nextMode) ? nextMode : "auto";
  server.value = policy && typeof policy.server === "string" ? policy.server : "";
  syncBrowserProxyFields();
}

export function syncBrowserProxyFields() {
  const mode = document.getElementById("browser-proxy-mode");
  const field = document.getElementById("browser-proxy-server-field");
  const server = document.getElementById("browser-proxy-server");
  if (!mode || !field || !server) return;
  const custom = mode.value === "custom";
  field.hidden = !custom;
  server.disabled = !custom;
  server.required = custom;
}

const clientStorageKey = "overleaf-switcher.chrome-clients";
// 普通档案按安装标识或目录选择，无痕只绑定当前连接号。
let selectedTarget = "";
let lastRegularTarget = "";
let clientNames = new Map();
const clientInfo = new Map();
let profileMenuMarkup = "";

export function restoreSelectedProfile() {
  try {
    state.selectedProfileName = window.localStorage.getItem(PROFILE_STORAGE_KEY) || "";
    const saved = JSON.parse(window.localStorage.getItem(clientStorageKey) || "{}");
    clientNames = new Map(saved.names);
    selectedTarget = saved.selected || "";
    if (saved.profile) clientInfo.set(selectedTarget, { profile: saved.profile, regular: true });
  } catch (_error) {}
}

export function saveSelectedProfile(name) {
  state.selectedProfileName = name;
  try {
    window.localStorage.setItem(PROFILE_STORAGE_KEY, name);
  } catch (_error) {}
}

// 只在用户选择或命名普通档案时写入，无痕目标不保存。
function selectTarget(key) {
  selectedTarget = key;
  try {
    window.localStorage.setItem(clientStorageKey, JSON.stringify({
      selected: key, profile: clientInfo.get(key)?.profile, names: [...clientNames],
    }));
  } catch (_error) {}
}

function discoveredProfiles(discovery = state.browserProfiles) {
  return discovery?.profiles || [];
}

function recentProfile() {
  const recent = discoveredProfiles().filter((profile) => profile.last_active);
  return recent.length === 1 ? recent[0] : null;
}

function selectedChromeProfile() {
  const profiles = discoveredProfiles();
  const client = selectedExtensionClient();
  return profiles.find((profile) => profile.name === state.selectedProfileName)
    || (client && keyProfile(clientKey(client))) || recentProfile() || profiles[0];
}

function profileLabel(profile) {
  const label = (item) => [item.display_name || item.name, item.email].filter(Boolean).join(" · ");
  const shared = discoveredProfiles().some((item) => item !== profile && label(item) === label(profile));
  return shared ? `${label(profile)} · ${profile.name}` : label(profile);
}

function clientKey(client) {
  return client.client_id || `~${client.connection_id}`;
}

function onlineClients() {
  return state.config?.extension_clients || [];
}

function regularClients() {
  return onlineClients().filter((client) => !client.incognito);
}

export function updateExtensionSelection() {
  const clients = onlineClients();
  if (typeof selectedTarget === "number" &&
      !clients.some((client) => client.incognito && client.connection_id === selectedTarget)) {
    selectedTarget = "";
  }
  for (const [key, info] of clientInfo) {
    if (!info.regular && !clients.some((client) => clientKey(client) === key)) clientInfo.delete(key);
  }
  for (const client of clients) {
    const key = clientKey(client);
    const info = clientInfo.get(key) || {};
    info.number ||= 1 + Math.max(0, ...Array.from(clientInfo.values(), (item) => item.number || 0));
    info.regular ||= Boolean(client.client_id) && !client.incognito;
    clientInfo.set(key, info);
  }
  // 手选的离线档案也保留。自动回选时优先恢复原档案，否则用最近接入的普通连接。
  if (selectedTarget) return;
  const regular = regularClients().filter((client) => !duplicateClient(client));
  if (regular.length && !regular.some((client) => clientKey(client) === lastRegularTarget)) {
    lastRegularTarget = clientKey(regular[regular.length - 1]);
  }
}

export function updateClientProfiles() {
  const discovery = state.browserProfiles;
  if (!discovery?.local_state_present || discovery.error) return;
  for (const client of onlineClients()) {
    clientInfo.get(clientKey(client)).profile = discovery.profiles
      .find((profile) => profile.connections?.includes(client.connection_id))?.name;
  }
  // 离线选中的目录首次连上扩展时，只接受该目录唯一的普通连接。
  if (typeof selectedTarget !== "string" || !selectedTarget.startsWith("profile:")) return;
  const profile = keyProfile(selectedTarget);
  const matches = regularClients().filter((client) => profile?.connections?.includes(client.connection_id));
  if (matches.length === 1 && !duplicateClient(matches[0])) selectedTarget = clientKey(matches[0]);
}

function currentTarget() {
  return selectedTarget || lastRegularTarget;
}

export function selectedExtensionClient() {
  const target = currentTarget();
  const match = onlineClients().find((client) =>
    target === (client.incognito ? client.connection_id : clientKey(client)));
  return match && !duplicateClient(match) ? match : null;
}

// 已有目标但没有可用的对应连接。旧服务不区分客户端，不适用此判断。
function targetUnavailable() {
  return Boolean(state.config?.extension_clients) && !selectedExtensionClient() &&
    Boolean(currentTarget() || onlineClients().length || discoveredProfiles().length);
}

export function extensionTargetReady() {
  return extensionBridgeConnected() && (!state.config?.extension_clients || Boolean(selectedExtensionClient()));
}

export function extensionTarget() {
  if (!extensionTargetReady()) throw new Error(profilePlaceholder());
  return selectedExtensionClient() || undefined;
}

function profileDirectory(key) {
  return key.startsWith("profile:") ? key.slice(8)
    : clientInfo.get(key)?.profile || clientNames.get(key)?.profile;
}

function keyProfile(key) {
  const name = profileDirectory(key);
  return discoveredProfiles().find((profile) => profile.name === name);
}

function keyName(key) {
  const saved = clientNames.get(key);
  if (saved?.name && !saved.profile) return saved.name;
  const profile = keyProfile(key);
  return profile ? profileLabel(profile) : saved?.name;
}

function offlineProfiles() {
  if (!state.config?.extension_clients) return [];
  const online = regularClients().map((client) => keyProfile(clientKey(client)));
  return discoveredProfiles().filter((profile) => !online.includes(profile));
}

// 优先使用最近匹配到该档案的安装，重连时可恢复选择。
function offlineKey(profile) {
  const known = [...clientInfo].reverse().find(([, info]) => info.regular && info.profile === profile.name);
  return known ? known[0] : `profile:${profile.name}`;
}

function selectedOfflineProfile() {
  const target = currentTarget();
  if (typeof target !== "string" || !state.config?.extension_clients) return null;
  if (!target && !regularClients().length) return selectedChromeProfile();
  const profile = keyProfile(target);
  return profile && offlineProfiles().includes(profile) ? profile : null;
}

function clientLabel(client) {
  const key = clientKey(client);
  const alias = client === selectedExtensionClient() && state.browserCurrentAccount?.saved_alias;
  const name = keyName(key)
    || [`Chrome 档案 ${clientInfo.get(key)?.number}`, alias].filter(Boolean).join(" · ");
  return client.incognito ? `无痕 · ${name}` : name;
}

export function profilePlaceholder() {
  if (state.serviceHealth === "unavailable") return "等待服务连接";
  const client = selectedExtensionClient();
  if (client) return clientLabel(client);
  const clients = onlineClients();
  const profile = selectedOfflineProfile();
  if (profile) return `${profileLabel(profile)} · 未连接`;
  if (clients.length && clients.every(duplicateClient)) return "档案标识重复";
  if (clients.length && !regularClients().length) return "仅无痕窗口已连接";
  if (clients.length) return "档案连接已变更，请重选";
  const target = currentTarget();
  const name = keyName(target) || profileDirectory(target);
  if (name) return `${name} · 未连接`;
  return "等待扩展连接";
}

function duplicateClient(client) {
  return client.client_id && onlineClients().some((other) => other !== client &&
    Boolean(other.incognito) === Boolean(client.incognito) && other.client_id === client.client_id);
}

function selectedValue() {
  const client = selectedExtensionClient();
  if (client) return String(client.connection_id);
  const profile = selectedOfflineProfile();
  return profile ? `profile:${profile.name}` : "";
}

// 已连接的在前，其余按档案顺序排列。无痕紧跟所属的普通档案。
function profileItems() {
  const profiles = discoveredProfiles();
  const online = onlineClients().map((client) => {
    const key = clientKey(client);
    const index = profiles.indexOf(keyProfile(key));
    const duplicate = Boolean(duplicateClient(client));
    return {
      value: String(client.connection_id),
      label: duplicate ? "档案标识重复" : clientLabel(client),
      connected: state.serviceHealth !== "unavailable" && !duplicate,
      disabled: duplicate,
      order: (index < 0 ? profiles.length + (clientInfo.get(key)?.number || 0) : index) + (client.incognito ? 0.5 : 0),
    };
  });
  const offline = offlineProfiles().map((profile) => ({
    value: `profile:${profile.name}`,
    label: keyName(offlineKey(profile)),
    connected: false,
    order: profiles.indexOf(profile),
  }));
  return [...online, ...offline].sort((a, b) => b.connected - a.connected || a.order - b.order);
}

export function renderTopProfile() {
  const select = document.getElementById("profile-select");
  const menu = select.closest(".compact-select");
  const summary = menu.querySelector("summary");
  const panel = menu.querySelector(".compact-select-panel");
  const avatar = document.getElementById("profile-avatar");
  const selected = selectedExtensionClient();
  const value = selectedValue();
  const items = profileItems();
  const current = items.find((item) => item.value === value);
  const label = current?.label || profilePlaceholder();
  if (selected?.client_id && !selected.incognito) {
    items.push({ value: "name", label: keyName(clientKey(selected)) ? "修改档案名称…" : "设置档案名称…" });
  }
  const markup = items.map((item) => `
    <button type="button" data-compact-select-target="profile-select" data-compact-select-value="${escapeAttr(item.value)}"
      aria-pressed="${item === current}" title="${escapeAttr(item.label)}" ${item.disabled ? "disabled" : ""}>
      ${item.value === "name" ? "" : `<span class="status-led ${item.connected ? "on" : "offline"}" role="img" aria-label="${item.connected ? "已连接" : "未连接"}"></span>`}
      <span class="profile-name">${escapeHtml(item.label)}</span>
    </button>`).join("");
  if (markup !== profileMenuMarkup) {
    const focused = panel.contains(document.activeElement) && document.activeElement.dataset.compactSelectValue;
    panel.innerHTML = profileMenuMarkup = markup;
    panel.hidden = !items.length;
    if (panel.hidden) menu.open = false;
    if (focused) {
      const button = panel.querySelector(`[data-compact-select-value="${CSS.escape(focused)}"]:enabled`);
      (button || summary).focus({ preventScroll: true });
    }
  }
  select.value = value;
  summary.querySelector(".profile-name").textContent = label;
  summary.title = label;
  summary.setAttribute("aria-label", `Chrome 档案：${label}`);
  avatar.textContent = current ? [...label][0].toUpperCase() : "?";
  avatar.title = label;
}

// 方向键展开菜单并移动选项，Escape 关闭菜单并把焦点留在档案框上。
export function handleProfileMenuKeydown(event) {
  const menu = event.currentTarget;
  if (event.key === "Escape" && menu.open) {
    event.preventDefault();
    menu.open = false;
    menu.querySelector("summary").focus({ preventScroll: true });
    return;
  }
  const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  const buttons = [...menu.querySelectorAll(".compact-select-panel button:enabled")];
  if (!step || !buttons.length) return;
  event.preventDefault();
  menu.open = true;
  const index = buttons.indexOf(document.activeElement);
  const next = index < 0
    ? buttons.find((button) => button.getAttribute("aria-pressed") === "true") || buttons[0]
    : buttons[index + step];
  next?.focus();
}

async function nameClient(client) {
  const profiles = discoveredProfiles();
  const input = document.createElement("input");
  input.maxLength = 80;
  input.setAttribute("aria-label", "档案名称");
  input.placeholder = "输入档案名称";
  input.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && !event.isComposing) closeConfirmDialog(true);
  });
  const choices = document.createElement("datalist");
  choices.id = "profile-names";
  choices.replaceChildren(...profiles.map((profile) => new Option("", profileLabel(profile))));
  input.setAttribute("list", choices.id);
  const currentName = keyName(clientKey(client));
  input.value = currentName || "";
  const confirm = showConfirmDialog({
    eyebrow: "Chrome 档案",
    title: currentName ? "修改档案名称" : "设置档案名称",
    message: state.browserCurrentAccount?.saved_alias
      ? `当前 Overleaf 账号：${state.browserCurrentAccount.saved_alias}`
      : "为当前连接选择或填写一个容易辨认的名称。",
    confirmText: "保存", tone: "info",
  });
  document.getElementById("confirm-message").after(input, choices);
  const accepted = await confirm;
  input.remove();
  choices.remove();
  if (!accepted) return;
  if (selectedExtensionClient()?.connection_id !== client.connection_id) {
    showToast({ tone: "warning", title: "档案连接已变更，请重新确认名称" });
    return;
  }
  const name = input.value.trim();
  const local = profiles.find((profile) => profileLabel(profile) === name);
  if (name) clientNames.set(client.client_id, { name: local?.display_name || name, profile: local?.name });
  else clientNames.delete(client.client_id);
  selectTarget(client.client_id);
  renderTopProfile();
  renderBrowserProfiles(state.browserProfiles);
  renderRuntimeHealthStrip(state.config);
}

export async function handleProfileSelectionChange(event) {
  const value = event.target.value;
  const summary = event.target.closest("details").querySelector("summary");
  summary.focus({ preventScroll: true });
  if (value === "name") {
    const client = selectedExtensionClient();
    renderTopProfile();
    if (client?.client_id && !client.incognito) await nameClient(client);
    summary.focus({ preventScroll: true });
    return;
  }
  if (!value) return;
  const client = onlineClients().find((c) => String(c.connection_id) === value);
  if (client && value === selectedValue()) {
    // 重选当前项只确认选择，不重复检测账号。
    const target = currentTarget();
    if (typeof target === "string") selectTarget(target);
    return;
  }
  const profile = offlineProfiles().find((p) => `profile:${p.name}` === value);
  if (client?.incognito) {
    if (typeof selectedTarget === "string" && selectedTarget) lastRegularTarget = selectedTarget;
    selectedTarget = client.connection_id;
  } else if (client) {
    selectTarget(clientKey(client));
  } else if (profile) {
    selectTarget(offlineKey(profile));
    saveSelectedProfile(profile.name);
  } else {
    return;
  }
  await refreshBrowserTarget();
}

export async function refreshProfileAndBridge() {
  const button = document.getElementById("profile-redetect");
  button.textContent = "重检中";
  try {
    await refresh();
  } finally {
    button.textContent = "重检";
  }
}

export function renderBrowserProfiles(discovery) {
  const install = document.getElementById("install-profile");
  const profiles = discoveredProfiles(discovery);
  install.hidden = !profiles.length || !window.__OVERLEAF_DESKTOP__?.openChromeExtensions;
  if (!install.hidden) {
    install.replaceChildren(...profiles.map((profile) => new Option(profileLabel(profile), profile.name)));
    install.value = selectedChromeProfile().name;
  }
  const container = document.getElementById("browser-profiles-list");
  if (!container) return;
  if (!browserProfileDiscoverySupported()) {
    container.innerHTML = `<div class="empty">当前后端不支持 Chrome 档案发现。</div>`;
    return;
  }
  if (!discovery) {
    container.innerHTML = `<div class="empty">Chrome 档案暂不可用。</div>`;
    return;
  }

  const source = discovery.user_data_dir || discovery.local_state_path || "";
  const sourceLine = source ? `<div class="muted">来源：${escapeHtml(source)}</div>` : "";
  if (discovery.error) {
    container.innerHTML = `<div class="empty">Chrome 档案暂不可用：${escapeHtml(discovery.error)}${sourceLine}</div>`;
    return;
  }

  if (!profiles.length) {
    const message = discovery.local_state_present
      ? "没有找到 Chrome 档案。"
      : "没有找到 Chrome Local State。";
    container.innerHTML = `<div class="empty">${escapeHtml(message)}${sourceLine}</div>`;
    return;
  }

  const client = selectedExtensionClient();
  const current = client && keyProfile(clientKey(client));
  container.innerHTML = profiles
    .map((profile) => {
      const cookieClass = profile.cookie_store_present ? "present" : "missing";
      const cookieText = profile.cookie_store_present ? "Cookie 存储存在" : "缺少 Cookie 存储";
      const selected = profile === current;
      return `
        <div class="list-item browser-profile-item">
          <div class="browser-profile-main">
            <strong>${escapeHtml(profile.display_name || profile.name || "Chrome 档案")}</strong>
            <span class="muted">${escapeHtml(profile.name || "-")} · ${escapeHtml(profile.email || "-")}</span>
          </div>
          <div class="browser-profile-badges" aria-label="档案状态">
            ${selected ? `<span class="pill present">${client.incognito ? "无痕窗口" : "当前档案"}</span>` : ""}
            <span class="pill ${cookieClass}">${escapeHtml(cookieText)}</span>
          </div>
        </div>
      `;
    })
    .join("");
}

export function renderTempProfilePreview(preview) {
  const container = document.getElementById("temp-profiles-preview");
  if (!container) return;
  if (!tempProfilePreviewSupported()) {
    container.innerHTML = `<div class="empty">当前后端不支持临时档案预览。</div>`;
    return;
  }
  if (!preview) {
    container.innerHTML = `<div class="empty">临时档案预览暂不可用。</div>`;
    return;
  }

  const candidateCount = Number(preview.candidate_count || 0);
  const candidateBytes = Number(preview.candidate_bytes || 0);
  const skippedCount = Number(preview.skipped_user_window_count || 0);
  const skippedBytes = Number(preview.skipped_user_window_bytes || 0);
  const items = Array.isArray(preview.items) ? preview.items : [];
  const summary = `
    <div class="list-item">
      <strong>临时档案清理预览</strong>
      <div class="muted">${candidateCount} 个候选 (${byteCountText(candidateBytes)})，已跳过 ${skippedCount} 个用户窗口档案 (${byteCountText(skippedBytes)})</div>
    </div>
  `;

  if (!items.length) {
    container.innerHTML = `${summary}<div class="empty">没有需要清理的临时 Chrome 档案。</div>`;
    return;
  }

  container.innerHTML =
    summary +
    items
      .map((item) => {
        const status = item.status || "unknown";
        const statusClass = status === "candidate" ? "pending" : "unknown";
        return `
          <div class="list-item">
            <strong>${escapeHtml(item.profile_name || "-")}</strong>
            <span class="pill ${statusClass}">${escapeHtml(statusText(status))}</span>
            <div class="muted">${byteCountText(item.bytes || 0)}</div>
          </div>
        `;
      })
      .join("");
}

export async function scanRuntimeArtifacts() {
  const button = document.getElementById("scan-artifacts");
  const status = document.getElementById("runtime-action-status");
  if (!runtimeDiagnosticActions().includes("runtime_artifacts")) {
    setTransientUiStatus(status, "操作不可用");
    recordClientRuntimeError({
      scope: "扫描项目产物",
      route: endpoints.runtimeArtifacts,
      error: new Error("当前后端不支持产物扫描"),
    });
    return;
  }
  button.disabled = true;
  reportUiOperationStart({
    status,
    shortMessage: "正在扫描",
    scope: "扫描项目产物",
    route: endpoints.runtimeArtifacts,
    message: "已开始扫描项目产物。",
  });
  try {
    const report = await fetchJson(endpoints.runtimeArtifacts);
    state.runtimeArtifacts = report;
    renderRuntimeArtifacts(report);
    renderRuntimeHealthStrip(state.config);
    reportUiOperationSuccess({
      status,
      shortMessage: "扫描完成",
      title: "项目产物扫描完成",
      scope: "扫描项目产物",
      route: endpoints.runtimeArtifacts,
      message: `发现 ${nonNegativeCount(report.item_count)} 个产物项，占用 ${byteCountText(report.total_bytes || 0)}。`,
    });
  } catch (error) {
    reportUiOperationFailure({
      status,
      shortMessage: "扫描失败，请查看日志",
      title: "项目产物扫描失败",
      scope: "扫描项目产物",
      route: endpoints.runtimeArtifacts,
      error,
    });
  } finally {
    button.disabled = false;
  }
}

function artifactKindLabel(kind) {
  if (String(kind).includes("node_modules")) return "前端依赖";
  if (String(kind).includes("cache")) return "临时缓存";
  if (kind === "web_build") return "网页构建";
  return "应用构建";
}

export function renderRuntimeArtifacts(report) {
  const container = document.getElementById("runtime-artifacts-list");
  if (!container) return;
  if (!runtimeDiagnosticActions().includes("runtime_artifacts")) {
    container.innerHTML = `<div class="empty">当前后端不支持产物扫描。</div>`;
    return;
  }
  if (!report) {
    container.innerHTML = `<div class="empty">尚未扫描产物</div>`;
    return;
  }

  const items = Array.isArray(report.items) ? report.items : [];
  const summary = `
    <div class="list-item">
      <strong>项目产物扫描</strong>
      <div class="muted">${items.length} 个项目，${byteCountText(report.total_bytes || 0)}</div>
      <div class="muted">${escapeHtml(report.workspace_dir || "-")}</div>
    </div>
  `;

  if (!items.length) {
    container.innerHTML = `${summary}<div class="empty">没有发现可跟踪的项目产物。</div>`;
    return;
  }

  container.innerHTML =
    summary +
    items
      .map((item) => {
        return `
          <div class="list-item">
            <strong>${escapeHtml(item.name || item.kind || "artifact")}</strong>
            <span class="pill pending">${escapeHtml(artifactKindLabel(item.kind))}</span>
            <div class="muted">${byteCountText(item.bytes || 0)} · ${escapeHtml(item.path || "-")}</div>
            <div class="muted">${escapeHtml(item.kind?.includes("cache") ? "可清理的临时缓存" : "可重新生成的构建产物")}</div>
          </div>
        `;
      })
      .join("");
}

export function renderSecretStorageFields(secretStorage) {
  const container = document.getElementById("secret-storage-fields");
  if (!container) return;
  const labels = { password: "账号密码", cookie: "登录 Cookie", git_token: "Git 令牌", card_number: "银行卡号", card_cvc: "卡片安全码" };
  container.innerHTML = (secretStorage?.sensitive_fields || []).map((field) => `
    <div class="config-row"><dt>${escapeHtml(labels[field.category] || "敏感字段")}</dt>
      <dd>${secretStorage.encrypted ? "已加密" : "未加密"}</dd></div>`).join("");
}

export function showRuntimeDiagnostics() {
  const config = state.config;
  if (!config) return;
  recordClientRuntimeInfo({ scope: "运行诊断", route: endpoints.config,
    message: JSON.stringify({ browser: config.browser_automation, storage: config.storage_status,
      secrets: config.secret_storage, capabilities: config.api_capabilities, desktop: desktopBridgeStatus(),
      artifacts: state.runtimeArtifacts }, null, 2) });
  applyRuntimeLogCollapsed(false);
  showToast({ tone: "info", title: "运行诊断已写入日志" });
}

export function byteCountText(value) {
  if (value === null || value === undefined) return "未创建";
  const bytes = Number(value) || 0;
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
}

export async function cleanupTempProfiles() {
  return cleanupRuntime(true);
}

export async function cleanupRuntimeArtifacts() {
  return cleanupRuntime(false);
}

async function cleanupRuntime(profiles) {
  const button = document.getElementById(profiles ? "cleanup-temp-profiles" : "cleanup-artifacts");
  const status = document.getElementById("runtime-action-status");
  const action = profiles ? "runtime_temp_profiles_cleanup" : "runtime_artifacts_cleanup";
  const route = profiles ? endpoints.cleanupTempProfiles : endpoints.cleanupRuntimeArtifacts;
  const label = profiles ? "临时档案" : "构建产物";
  const scope = `清理${label}`;
  if (!runtimeCleanupActions().includes(action)) {
    reportUiOperationFailure({
      status,
      shortMessage: "操作不可用",
      title: `${label}清理不可用`,
      scope,
      route,
      error: new Error(profiles ? "当前后端不支持临时档案清理" : "当前后端不支持产物清理"),
    });
    return;
  }
  const confirmed = await showConfirmDialog({
    eyebrow: profiles ? "运行清理" : "产物清理",
    title: profiles ? "清理临时 Chrome 档案" : "清理可跟踪的构建产物",
    message: profiles
      ? "只清理本程序创建的临时 Chrome 档案，浏览器自动登录保留的用户窗口会跳过。"
      : "仅清理当前 workspace 内可跟踪的构建产物和 Python cache，不包含 data、backups 和账号文件。",
    points: profiles
      ? ["不会删除账号数据、Cookie、卡片、地址或备份。", "清理失败的条目会保留在结果里，便于后续复查。"]
      : ["建议先查看产物扫描结果，再执行清理。", "可复用构建缓存默认保留，除非后端报告为可清理产物。"],
    confirmText: scope,
    tone: profiles ? "warning" : "danger",
  });
  if (!confirmed) {
    showToast({ tone: "info", title: "已取消清理", message: profiles ? "临时 Chrome 档案未被修改。" : "构建产物未被修改。" });
    return;
  }

  button.disabled = true;
  reportUiOperationStart({
    status,
    shortMessage: "正在清理",
    scope,
    route,
    message: `已提交${label}清理。`,
  });
  try {
    const report = await postJson(route, { confirm_cleanup: true });
    const removed = nonNegativeCount(report.removed_count);
    const failed = nonNegativeCount(report.failed_count);
    const detail = profiles
      ? `已清理 ${removed} 个，失败 ${failed} 个，跳过 ${nonNegativeCount(report.skipped_user_window_count)} 个用户档案。`
      : `已清理 ${removed} 个产物项，失败 ${failed} 个，释放 ${byteCountText(report.removed_bytes || 0)}。`;
    reportUiOperationSuccess({
      status,
      shortMessage: failed ? "清理部分完成" : "清理完成",
      title: `${label}清理完成`,
      scope,
      route,
      message: detail,
      tone: failed ? "warning" : "success",
    });
    if (profiles) {
      await refresh();
    } else if (runtimeDiagnosticActions().includes("runtime_artifacts")) {
      const scan = await fetchJson(endpoints.runtimeArtifacts);
      state.runtimeArtifacts = scan;
      renderRuntimeArtifacts(scan);
      renderRuntimeHealthStrip(state.config);
    }
  } catch (error) {
    reportUiOperationFailure({
      status,
      shortMessage: "清理失败，请查看日志",
      title: `${label}清理失败`,
      scope,
      route,
      error,
    });
  } finally {
    button.disabled = false;
  }
}

export function renderError(error) {
  if (state.serviceHealth === "ok") void checkServiceHealth();
  document.getElementById("dashboard-grid").innerHTML =
    `<div class="error">服务暂不可用，请查看运行日志。</div>`;
}

export async function saveBrowserProxyPolicy(event) {
  event.preventDefault();
  const mode = document.getElementById("browser-proxy-mode");
  const server = document.getElementById("browser-proxy-server");
  const button = document.getElementById("browser-proxy-save");
  const status = document.getElementById("browser-proxy-status");
  if (!mode || !server || !button || !status) return;

  const customServer = server.value.trim();
  if (mode.value === "custom" && !customServer) {
    setTransientUiStatus(status, "请输入代理地址", 4600);
    recordClientRuntimeInfo({
      scope: "浏览器网络策略",
      route: endpoints.updateBrowserProxy,
      message: "自定义代理模式缺少代理地址。",
    });
    return;
  }

  button.disabled = true;
  reportUiOperationStart({
    status,
    shortMessage: "正在保存",
    scope: "浏览器网络策略",
    route: endpoints.updateBrowserProxy,
    message: "已提交浏览器网络策略保存。",
  });
  try {
    const config = await postJson(endpoints.updateBrowserProxy, {
      mode: mode.value,
      server: mode.value === "custom" ? customServer : null,
    });
    state.config.browser_proxy_policy = config.browser_proxy_policy;
    renderConfig(state.config);
    reportUiOperationSuccess({
      status,
      shortMessage: "已保存",
      title: "浏览器网络策略已保存",
      scope: "浏览器网络策略",
      route: endpoints.updateBrowserProxy,
      message: `已切换为 ${browserProxyModeLabel(mode.value)}。`,
    });
  } catch (error) {
    reportUiOperationFailure({
      status,
      shortMessage: "网络策略保存失败，请查看运行日志",
      title: "网络策略保存失败",
      scope: "浏览器网络策略",
      route: endpoints.updateBrowserProxy,
      error,
    });
  } finally {
    button.disabled = false;
  }
}

export function browserProxyModeLabel(mode) {
  return (
    {
      auto: "自动（直连优先）",
      inherit_system: "继承系统代理",
      direct: "直连",
      custom: "自定义代理",
    }[mode] || "自动（直连优先）"
  );
}
