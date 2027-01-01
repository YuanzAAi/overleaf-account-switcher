import { endpoints, state } from "./state.js";
import { agentNames, escapeHtml, escapeAttr } from "./format.js";
import { iconSvg } from "./icons.js";
import { fetchJson } from "./http.js";
import { postJson, updateTasks } from "./sync.js";
import { makeTaskId, registerPendingAccountOperation } from "./tasks/list.js";
import { reportUiOperationFailure, reportUiOperationSuccess, showConfirmDialog, showToast } from "./feedback.js";
import { renderConfig, renderOnboarding, selectedExtensionClient } from "./settings.js";

const pending = new Set();
const SYNC_SKILLS_STORAGE_KEY = "overleaf-switcher.sync-skills-on-switch";

export function renderSkills(config = state.config) {
  const container = document.getElementById("skills-list");
  if (!container) return;
  const skills = config?.skills || [];
  container.closest(".settings-card").hidden = !skills.length;
  renderSwitchScope(config);
  container.innerHTML = skills.map(({ agent, path, installed }) => `
    <div class="skill-row">
      <div class="skill-info"><strong>${escapeHtml(agentNames[agent] || agent)}</strong>
        <span class="pill ${installed ? "ready" : "pending"}">${installed ? "已安装" : "未安装"}</span>
        <span class="muted skill-path">${escapeHtml(path || "未找到用户目录")}</span>
      </div>
      <div class="settings-action-row">
        ${[["install", "download", installed ? "已安装" : "安装"], ...(installed ? [["update", "refresh", "更新"], ["uninstall", "trash", "卸载"]] : [])].map(([action, icon, label]) => `
          <button class="ui-btn" type="button" data-skill-agent="${escapeAttr(agent)}" data-skill-action="${action}" ${pending.has(agent) || !path ? "disabled" : ""}>${iconSvg(icon)}<span>${label}</span></button>
        `).join("")}
      </div>
    </div>`).join("");
}

function canSyncSkills(config) {
  return !selectedExtensionClient()?.incognito && config?.skills?.some((item) => item.installed);
}

export function renderSwitchScope(config = state.config) {
  document.querySelector(".account-switch-scope").hidden = !canSyncSkills(config);
}

export function syncSkillsOnSwitch() {
  return Boolean(canSyncSkills(state.config) && document.getElementById("account-toolbar-sync-skills")?.checked);
}

export function setupSyncSkillsPreference() {
  const checkbox = document.getElementById("account-toolbar-sync-skills");
  if (!checkbox) return;
  try {
    checkbox.checked = window.localStorage.getItem(SYNC_SKILLS_STORAGE_KEY) === "true";
  } catch (_) {
    // 受限 WebView 可能禁用本地存储。
  }
  checkbox.addEventListener("change", () => {
    try {
      window.localStorage.setItem(SYNC_SKILLS_STORAGE_KEY, String(checkbox.checked));
    } catch (_) {
      // 受限 WebView 可能禁用本地存储。
    }
  });
}

export async function manageSkill(button) {
  if (!button || button.disabled) return;
  const { skillAgent: agent, skillAction: action } = button.dataset;
  if (pending.has(agent)) return;
  if (action === "install" && state.config?.skills?.find((item) => item.agent === agent)?.installed) {
    showToast({ tone: "info", title: `${agentNames[agent]} skills 已安装` });
    return;
  }
  if (action === "uninstall" && !await showConfirmDialog({ title: `卸载 ${agentNames[agent]} 的 Overleaf skills`, message: "仅移除 skills 文件，账号状态、缓存和自定义文件会保留。", confirmText: "卸载", tone: "warning" })) return;
  const title = `${agentNames[agent]} skills ${{ install: "安装", update: "更新", uninstall: "卸载" }[action]}`;
  pending.add(agent);
  renderSkills();
  try {
    const taskId = makeTaskId("skills", agent);
    const task = await postJson(endpoints.skills, { agent, action, task_id: taskId });
    const terminal = await new Promise((resolve) => {
      registerPendingAccountOperation(taskId, resolve);
      updateTasks([task], { incremental: true });
    });
    if (terminal.phase === "failed") throw new Error(terminal.error || terminal.message);
    reportUiOperationSuccess({ title, scope: title, route: endpoints.skills,
      message: terminal.message, tone: terminal.phase === "cancelled" ? "info" : "success" });
    state.config.skills = (await fetchJson(endpoints.config)).skills;
    renderConfig(state.config);
    renderOnboarding(state.config);
  } catch (error) {
    reportUiOperationFailure({ title: `${title}失败`, scope: title, route: endpoints.skills, error });
  } finally {
    pending.delete(agent);
    renderSkills();
  }
}
