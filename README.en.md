<p align="center">
  <img src="apps/desktop/src-tauri/icons/128x128@2x.png" alt="MOGA" width="112" height="112">
</p>

<h1 align="center">Make Overleaf Great Again</h1>

<p align="center"><strong>Overleaf Account Switcher · A modern Overleaf workflow</strong></p>
<p align="center">Connect your agent, switch accounts seamlessly, and migrate projects so large papers aren't held back by compile timeouts.</p>
<p align="center"><a href="README.md">简体中文</a> · <strong>English</strong></p>

<p align="center">
  <a href="#development"><img src="https://img.shields.io/badge/Rust-Tauri_2-222222?style=flat-square&amp;logo=rust" alt="Rust + Tauri 2"></a>
  <a href="#download"><img src="https://img.shields.io/badge/Windows-x64-0078D4?style=flat-square" alt="Windows x64"></a>
  <a href="#download"><img src="https://img.shields.io/badge/macOS-arm64_%2F_x64-555555?style=flat-square&amp;logo=apple" alt="macOS arm64 / x64"></a>
  <a href="#docker"><img src="https://img.shields.io/badge/Docker-amd64_%2F_arm64-2496ED?style=flat-square&amp;logo=docker&amp;logoColor=white" alt="Docker amd64 / arm64"></a>
</p>

<p align="center">
  <a href="#about">Background</a> · <a href="#features">Features</a> · <a href="#architecture">How it works</a> ·
  <a href="#download">Downloads</a> · <a href="#quick-start">Quick start</a> ·
  <a href="#skills">Overleaf Skills</a> · <a href="#docker">Docker</a> · <a href="#structure">Project structure</a>
</p>

<a id="about"></a>

## As LaTeX gets easier

As LLMs improve, LaTeX typesetting and compilation become easier to get into. Agents can help set up a TeX environment, edit a paper, debug compilation errors, and produce a PDF. Often, you can simply describe the task. With permission, an agent can also work directly with local references, experiment data, and figures, without making you upload everything first.

Before that, Overleaf was the natural choice for many of us:

- **Start writing without configuring a toolchain.** No need to begin by installing TeX Live or MiKTeX, then sorting out engines, packages, fonts, and template compatibility.
- **Let the cloud do the compiling.** Compilation can be demanding. Moving it off your machine is useful, especially on less powerful hardware.
- **Templates and real-time collaboration.** Start with a working template, edit and discuss alongside coauthors, and stop passing files around or guessing which version is final.

Those benefits still matter. But writing now extends beyond the browser: an agent can configure pdfLaTeX, XeLaTeX, or LuaLaTeX for a project, run latexmk, and use local material to make edits. **LaTeX is getting easier to work with. Overleaf should fit into that modern workflow too.**

Although Overleaf has AI features of its own, repeatedly uploading material, moving context, and synchronizing edits is still a chore when your references, data, and tools live locally. Large projects can also hit the Free plan's compile timeout. Moving to another account with suitable entitlements means dealing with project migration, collaboration access, and agent credentials all over again.

An agent can handle much of a LaTeX writing workflow, but going all-in on agents is still some way from how we actually work, especially on research papers: eventually, a person needs to take over and revise. Overleaf still makes it easy to **tweak the text by hand, compile, and see the resulting PDF right away**. What we need is a bridge between agent-written drafts and hands-on editing. Connecting Overleaf to modern tools and addressing its friction points can make it that bridge. Make Overleaf great again. **Overleaf Account Switcher is a local-first workspace for Overleaf accounts and projects.** Its companion [overleaf-skills](https://github.com/YuanzAAi/overleaf-skills) lets Codex, Claude Code, and Antigravity use local material, edit Overleaf projects, compile in the cloud, and retrieve the PDF. When you need another account, project migration, the browser session, and skills credentials move together. Keep cloud collaboration and let your agent take part, without moving everything by hand.

<a id="features"></a>

## Features

| Area | Capabilities |
| --- | --- |
| Account management | Card and list views, search and filters, bulk selection, aliases, password login, Cookie import, queued file imports, and single-file or multi-file exports. |
| Sessions and credentials | HTTP-first Cookie recovery, Git token status and generation, and remote password changes, with browser fallback when needed; local password updates and credential copying and status checks. |
| Browser account switching | Switch within the current Chrome profile, verify the target identity, refresh subscription information, and optionally migrate projects and synchronize skills credentials. |
| Project management | Independent per-account project windows with search and refresh, copy, rename, ZIP download, PDF compilation and download, archive, and trash controls; choose projects before switching while preserving their order and verifying target access. |
| Overleaf Skills | Install, update, and uninstall Codex / Claude Code / Antigravity skills and synchronize the current account's credentials so agents can edit projects, inspect Git history, compile in the cloud, and download PDFs, source, and logs. |
| Registration and subscriptions | 7-day and 21-day trial options, concurrent new-account registration, per-account inputs and optional one-card-per-account selection, reCAPTCHA and email verification, address and payment forms, existing-account eligibility checks, plan changes, trial extensions, and cancellation of renewal. |
| Cards and addresses | Bulk card imports, BIN filters, new / used / failed statuses, card-selection policies, selected exports and deletion, plus address retrieval, selection, and copying. |
| Tasks and runtime | Concurrent queues, account locks, user-input waits, cancellation and retries, live logs, proxy settings, application updates, browser profiles, and temporary-file cleanup. |

### Why Overleaf Account Switcher

- **Bring your agent into the paper workflow.** Connect local material, Overleaf projects, and compiled PDFs with less uploading and copy-pasting.
- **Move projects as you switch accounts.** When moving to an account with premium entitlements, handle project ownership and access as part of the switch.
- **Keep your browser and skills on the same account.** Optionally synchronize Cookies and Git tokens during a browser switch instead of configuring each tool separately.
- **Recover from an expired Cookie.** Accounts with saved passwords try HTTP login first, reusing device credentials saved after browser verification. These credentials are stored per account in the system keyring. If the server no longer accepts them or requires reCAPTCHA, login continues in the browser. Temporary profiles are cleaned up after the session.
- **Keep compile timeouts out of the way.** With multiple accounts that have premium entitlements, browser switching and project migration let you move work to another premium account instead of staying constrained by the Free plan's compile limit.

Compile limits generally follow the **project owner's** plan; switching a collaborator's account alone does not increase them. Overleaf Account Switcher does not alter entitlements. Trial eligibility and duration come from Overleaf. See [Overleaf's premium feature documentation](https://docs.overleaf.com/getting-started/free-and-premium-plans/premium-features).

<p align="center">
  <img src="docs/images/accounts-light.png" alt="Account workspace showing plans, expiry, credential status, browser switching, and execution logs" width="1000">
</p>

Git token retrieval reuses a complete locally stored token when more than 7 days remain before expiry. Generation is attempted when the token is missing, its expiry is unknown, or 7 days or less remain.

### Trials, cards, and concurrency

Import cards in bulk and filter by BIN and status. Registration draws from the selected card pool and retrieves a billing address automatically. Card policies support new cards first, followed by used and failed cards, or new cards only. Expired cards are excluded.

- **7 days or 21 days.** The 7-day option follows the base trial flow. The 21-day option then attempts to accept an additional 14 days and verifies that the remote expiry has actually advanced. The flow subsequently confirms the switch to Pro annual and cancellation of renewal before saving the account. Trial duration and progress on account cards come from the actual subscription, not the selected number of days.
- **New and existing accounts.** New-account registration defaults to one task. Concurrent mode provides a separate alias, email, and password row for each account; a blank alias uses the email prefix. Existing accounts remain single-task and can use a saved account, email and password, or Cookie. Eligibility checks combine subscription state with the relevant trial-plan page: Free alone does not imply eligibility.
- **Independent tasks.** Each concurrent account has its own browser session, progress, logs, verification-code input, and cancellation control. A failed task or closed browser does not cancel the other accounts' tasks. Users complete reCAPTCHA in the corresponding browser.
- **One card per account.** When enabled, accounts in the batch use distinct cards, and concurrency is capped by the valid cards matching the selected BIN and policy. Otherwise, cards may be reused under that policy. Card reservations are released after the batch ends; later tasks select cards according to their current status.

After payment submission, cancellation, a network timeout, or unfinished verification leaves the browser open for manual review. Check whether the subscription took effect and renewal was cancelled before closing the window. Stopping the task does not reverse a payment already sent.

### Project management and selective migration

Each account has an independent project window showing the project name, Owner, and last modification time, with search, select-all, and refresh controls. Operations such as copying, renaming, and archiving reload the list. The workspace, archive, and trash are separate views, with unarchive, restore, and owner-confirmed permanent deletion available where applicable.

When migration is enabled, switching first opens a selection of the source account's workspace projects, all selected by default. Archived and trashed projects are excluded. Closing this window before confirming does not start the switch. Once confirmed, only selected projects are migrated, preserving their relative order in the source list. Owned projects are copied to the target account; shared projects are rejoined and their access verified. The browser switches afterward, with optional skills credential synchronization.

If a clone request times out or returns a server error, the task rechecks the project list for the copy. An unresolved result is reported as a failure without repeating the clone in that run. Check the remote projects before retrying the switch.

<a id="architecture"></a>

## How it works

### How the parts connect

<p align="center">
  <img src="docs/images/architecture.png" alt="Overleaf Account Switcher architecture and connected workflows" width="1200">
</p>

Desktop and Docker share the `apps/web` interface and Rust service. Tauri handles desktop windows, the tray, native file dialogs, and the local service lifecycle; Docker exposes the same HTTP API and Web UI. The interface submits operations over HTTP and receives task state and logs over SSE.

The service separates account credentials, project management and migration, registration and subscriptions, and card and address resources. `api` dispatches operations and `runtime` manages tasks. Three complementary paths reach Overleaf: `overleaf-api` reuses Cookies and CSRF tokens for account and project requests; `browser` uses CDP to drive a separate Chrome session for interactive login, registration, and human verification; and the WebSocket extension bridge handles Cookies, tabs, and acknowledgments for seamless switching in the everyday Chrome profile.

`storage` keeps account, card, and address metadata separate from sensitive fields such as passwords, Cookies, and Git tokens, using keyring references in business records. Desktop data stays on the local machine; Docker data lives in the mounted data directory. `overleaf-skills` is a separate agent tool: the workspace installs it and synchronizes credentials, while agents use Cookies to read and compile projects and Git for edits and history. The workspace does not invoke skills to carry out its own operations. The Chrome extension and agents run on the host.

### How the backend executes a task

The first diagram maps modules and access paths. The second expands the shared task lifecycle and registration state machine. Existing-account operations begin with session validation or recovery; registration proceeds through verification, payment, subscription confirmation, and cleanup. Green arrows trace registration, while failure or cancellation can occur at any step. SSE streams state throughout execution, not just at completion.

<p align="center">
  <img src="docs/images/backend-workflow.png" alt="Backend tasks and registration state machine: session recovery, account and project operations, human verification, card payment, subscription confirmation, extension and cancellation, persistence, and independent cleanup" width="1200">
</p>

- **Requests and execution are separate.** `runtime/server` receives requests and `api` dispatches operations. `runtime/tasks` tracks account locks, progress, and retry information. Long-running work executes in the background while SSE sends task snapshots to the interface.
- **Session recovery uses a shared path.** `accounts/session` verifies identity; `api/credential_jobs` attempts protocol login before switching to a separate browser when needed. reCAPTCHA or email verification waits for user input, then the original task resumes. Password changes and Git token operations use the same task entry point.
- **Registration advances on confirmed state, not successful clicks.** `workflows/registration` defines the steps, while `api/registration` drives the browser and checks actual state. Waiting for reCAPTCHA or an email code pauses only the relevant task. Payment must lead to a confirmed subscription; accepting an extension must advance the expiry, followed by confirmation of the plan change and cancellation of renewal. An unconfirmed extension produces a warning; the flow still proceeds to cancellation and saves the actual duration instead of assuming 21 days.
- **Switching migrates first, then commits after extension acknowledgments.** `projects/migration` optionally copies or rejoins projects and checks access. The current account is saved only after the extension sets the Cookie, refreshes tabs, and reads the expiry successfully. Subscription refresh and optional skills synchronization follow. Failures in those follow-up steps are reported separately, not as a failed account switch.

Other features reuse the same task and session infrastructure with their own execution paths:

| Operation | Execution and confirmation |
| --- | --- |
| Account maintenance | `accounts/io` handles imports and exports; `api/credential_jobs` orchestrates session recovery, password changes, and Git token operations. Recovered Cookies are identity-checked before saved credentials are updated. |
| Projects and downloads | `api/projects` uses `overleaf-api` for project operations and cloud compilation. Project permissions govern access; compile timeouts and errors enter the task log with readable explanations. ZIP / PDF payloads pass through memory: desktop writes a file only after a save path is confirmed, while Web UI delegates downloads to the browser. |
| Registration resources and persistence | `resources` selects cards by BIN, expiry, and policy and supplies addresses. After subscription management finishes, the task collects the Cookie, actual expiry, and Git token when required by the selected setting. Identity and required data are checked before saving the account; submitting payment alone does not mark it complete. |

Network waits for login, Git token operations, and password changes run outside the commit lock. Saving rereads the latest account data and checks that the session has not changed; batch subscription checks run concurrently. Concurrent registration keeps input, progress, and sessions separate for each account. Cancelled browser tasks finish session cleanup before releasing account locks; card reservations are released when the batch ends. Browser account switching remains serial to prevent competing changes to the current browser account.

<a id="download"></a>

## Downloads

Choose your platform from [GitHub Releases](https://github.com/YuanzAAi/overleaf-account-switcher/releases):

| Platform | File | Run it |
| --- | --- | --- |
| Windows x64 | `overleaf-windows-x64.exe` | Run directly; the service and extension are embedded. |
| Windows x64 portable | `overleaf-windows-x64-portable.zip` | Extract and run `overleaf-desktop.exe`; includes a separate service and extension directory. |
| macOS Apple Silicon | `overleaf-macos-arm64-portable.zip` | Extract and open the `.app`. |
| macOS Intel | `overleaf-macos-x64-portable.zip` | Extract and open the `.app`. |
| Docker | `ghcr.io/yuanzaai/overleaf-account-switcher:latest` | Use [Docker Compose](#docker). |

If macOS cannot verify the developer on first launch, confirm the download source, then use **System Settings → Privacy & Security → Open Anyway**.

<a id="quick-start"></a>

## Quick start

### Requirements

- **Windows:** Windows 10 / 11 x64, Google Chrome, and [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
- **macOS:** Google Chrome, normally installed in `/Applications`.
- **Skills integration:** assumes you already use Codex, Claude Code, or Antigravity; Python 3.10+ and Git must be available on `PATH`.

Prebuilt packages do not need Rust, Node.js, or a local TeX installation. Use current stable Chrome. Login and registration create separate temporary profiles automatically; there is no extra "temporary Chrome" executable to locate.

### Connect and use

1. **Open the application.** Run the Windows EXE or macOS `.app`. Once the service starts, you can also use `http://127.0.0.1:8765/` in a browser.
2. **Load the extension.** Open `chrome://extensions/` in the target Chrome profile, enable **Developer mode**, select **Load unpacked**, and choose the directory shown by the app.
3. **Add accounts.** Import account files, paste a Cookie, or log in with an email and password. Follow task prompts for reCAPTCHA or email verification.
4. **Connect your agent.** Install the skills under Settings. Enable project migration and skills account sync as needed, then switch accounts.

<details>
<summary>Extension connection guide</summary>

<p align="center">
  <img src="docs/images/extension-setup.png" alt="Chrome extension loading and connection checks" width="820">
</p>

The standalone EXE extracts the extension automatically. Portable packages include a `chrome_extension` folder. After an in-place update, restart Chrome or click **Reload** on the extensions page. To switch accounts in Incognito, enable **Allow in Incognito** in the extension's details and select the Incognito window in the top bar.

</details>

Closing the desktop window hides it to the tray. Choose **Exit** from the tray menu to quit completely. User data lives outside the application directory.

### Updates

Check for a new release under **Settings → Application updates**. On desktop, choose **Download and update** to verify the download, replace the application, and restart while keeping account data. Finish or cancel active tasks first. Docker users can copy the Compose update commands from the same section and run them in the deployment directory. For a pinned image version, first set `OVERLEAF_IMAGE` in `.env` to the target image shown there.

<a id="skills"></a>

## Overleaf Skills

[overleaf-skills](https://github.com/YuanzAAi/overleaf-skills) also works independently. Codex, Claude Code, and Antigravity share a Python CLI, with native skill entry points for each agent. No additional MCP service or pip dependencies are required.

<p align="center">
  <img src="docs/images/skills.png" alt="Skills installation and account synchronization for Codex and Claude Code" width="1000">
</p>

After installation and account synchronization, ask your agent:

> Use overleaf-skills to list my Overleaf projects. Read the paper's main.tex, then update the results section using my local experiment outputs. Show me the changes for approval, push them to Overleaf, compile, and download the PDF.

You can also ask, “Suggest edits to the discussion as tracked changes.” Accept or reject each change in Overleaf.

Cookies support reading, tracked changes, compilation, and downloads. Committing files and viewing history require [Overleaf Git integration](https://docs.overleaf.com/integrations-and-add-ons/git-integration-and-github-synchronization/git-integration) and a Git token. Account synchronization requires both a Cookie and a Git token; if either is missing, the application reports it and preserves the previous skills state.

Synchronization applies to subsequent commands. Copies have new project IDs, so ask the agent to list projects again and confirm its target.

<a id="docker"></a>

## Docker

Install Docker Engine / Docker Desktop and Compose v2, then download this repository. Create `.docker-keyring-password` in the repository root with a single line containing a strong password you generated. It unlocks the persistent keyring; keep a secure backup.

Set the image in a root-level `.env` file:

```dotenv
OVERLEAF_IMAGE=ghcr.io/yuanzaai/overleaf-account-switcher:latest
```

```sh
docker compose -f docker/compose.yml pull
docker compose -f docker/compose.yml up -d
```

Open `http://127.0.0.1:8765/` in Chrome on the host. To switch accounts, download the extension from the setup guide, unzip it and load the `chrome_extension` directory. To update, replace the files in that directory and reload the extension.

Login and registration tasks use a separate browser inside the container. When reCAPTCHA is required, choose **Open task browser** in the task's waiting area or Settings to complete it. Continue everyday account operations in the Web UI.

Compose mounts each agent's native skills and account-state directories on the host. For installed clients with empty skills directories, set `OVERLEAF_SKILL_CLIENTS=antigravity` in `.env` (use commas for multiple clients: `codex,claude,antigravity`). The host needs Python and Git, and Docker needs read/write access to those directories. For existing deployments, update `docker/compose.yml` too.

<details>
<summary>Data, ports, and source builds</summary>

Account data persists in the `data` named volume. `docker compose down` keeps it; `down -v` deletes it. Keep the keyring password with your data backup.

`OVERLEAF_WEB_PORT` and `OVERLEAF_BROWSER_PORT` change the host ports for the Web UI and task browser. The extension connects to `localhost:9876`; keep that port accessible.

Ports bind to localhost by default. For remote deployment, use controlled access such as SSH tunnels rather than exposing the API or task browser directly to the internet. Skills mounts refer to the Docker host; agents on a different machine need credentials configured there.

Build from source:

```sh
docker compose -f docker/compose.yml up -d --build
```

</details>

<a id="faq"></a>

## FAQ

### Do Chrome and skills paths need manual configuration?

Usually not for standard installations. Windows checks Chrome under the current user's directory and Program Files. macOS checks `/Applications/Google Chrome.app`. Chrome 136's restrictions on debugging the default profile do not affect the separate temporary profiles used here.

<details>
<summary>Default locations and overrides</summary>

| Item | Location / setting |
| --- | --- |
| Windows data | `%USERPROFILE%/.OverleafAccountSwitcher/data`, with temporary profiles in sibling `tmp` |
| macOS data | `~/.local/share/.OverleafAccountSwitcher/data`; respects `XDG_DATA_HOME` |
| Custom data / temporary paths | `OVERLEAF_SWITCHER_DATA_DIR` / `OVERLEAF_SWITCHER_TMP_DIR` |
| Chrome executable | `OVERLEAF_SWITCHER_CHROME_PATH`; on macOS, point to `.app/Contents/MacOS/Google Chrome` |
| Chrome profile root | `OVERLEAF_SWITCHER_CHROME_USER_DATA_DIR`, the directory containing `Local State` |
| Codex skills | `~/.codex/skills/overleaf-skills` |
| Claude Code skills | `~/.claude/skills/overleaf-skills` |
| Antigravity skills | `~/.gemini/config/skills/overleaf-skills` |
| Skills state / cache | `<agent-home>/overleaf-skills/state.json` / `cache` |

Set environment variables before launching the app. The skills installer invokes `python` on Windows and `python3` on macOS. When launching from Finder, make sure those commands are available to the application.

If you customize `OVERLEAF_SKILL_STATE_DIR`, use the same directory for the application and agent. Explicit credentials and `OVERLEAF_SESSION` / `OVERLEAF_GIT_TOKEN` override the state file. Check them first if the agent keeps using an old account after a switch.

</details>

### What survives project migration?

Owned projects are copied to the target account. Shared projects are rejoined when permissions allow, with copying used where needed. Copies have new IDs, and history, comments, and collaboration relationships may not be preserved unchanged. Some migration paths enable link sharing or send invitations. Back up important projects and check content and access afterward.

### How do I turn off telemetry?

Choose on first launch or turn it off at any time under **Settings → Product telemetry**. When enabled, MOGA sends a random installation ID, platform and app version, feature usage, task outcomes, durations, and error categories to a third-party analytics service. Automatic telemetry excludes account details, credentials, project content, paths, and raw logs. MOGA sends your selected topic and any description you enter only when you click **Send feedback**. Standalone Overleaf Skills sends no telemetry.

### Where are accounts and credentials stored?

Passwords, Cookies, Git tokens, card numbers, and security codes are stored in the system keyring; internal JSON stores references. Explicit exports and skills `state.json` contain plaintext credentials. Do not publish them or commit them to Git. Use export / import when moving between machines, not a copy of internal JSON alone.

This project is not affiliated with Overleaf. Use accounts and projects you own or are authorized to access, and follow trial eligibility and payment rules. Subscription operations may incur real charges.

<a id="structure"></a>

## Project structure

```text
overleaf-account-switcher/
├── apps/
│   ├── web/               # Account, project, registration, resource and settings pages; state, logs and themes
│   └── desktop/           # Tauri windows, tray, dialogs, clipboard and service process management
├── crates/
│   ├── core/              # Account, project and card models with foundational rules
│   ├── storage/           # Data locations, account and resource persistence, system keyring
│   ├── browser/           # Chrome profiles, CDP automation, browser lifecycle and extension bridge
│   ├── overleaf-api/      # Overleaf sessions, credentials, subscriptions and project APIs; response parsing
│   ├── workflows/         # Registration, subscription and project migration workflow definitions
│   └── service/           # Local API, account operations, task orchestration, concurrency and skills
├── chrome_extension/      # Browser-session operations and WebSocket bridging
├── docker/                # Container environment, Compose configuration and browser runtime
├── scripts/               # Windows and macOS packaging scripts
├── docs/                  # Product screenshots and system diagrams
├── .github/workflows/     # Automated builds, GitHub Releases and Docker image publishing
└── Cargo.toml             # Rust workspace and shared dependency configuration
```

<a id="development"></a>

## Development and builds

The Rust workspace implements the service and business logic. Tauri 2 supplies the desktop window, tray, and native integration. esbuild bundles the vanilla JavaScript / CSS interface.

Use current stable Rust (minimum 1.88), Node.js 22, and npm. Windows needs MSVC and Visual Studio C++ Build Tools; macOS needs Xcode Command Line Tools.

```sh
npm --prefix apps/web ci
npm --prefix apps/desktop ci
```

Windows:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package-desktop.ps1
```

macOS:

```sh
bash scripts/package-macos.sh aarch64-apple-darwin
# Intel: bash scripts/package-macos.sh x86_64-apple-darwin
```

Artifacts are written to `target/desktop-package/`. The [build workflow](.github/workflows/build.yml) supports manual builds; pushing a `v*` tag builds and publishes desktop artifacts and Docker images.

## Acknowledgments

- [Overleaf](https://www.overleaf.com/) and the TeX / LaTeX ecosystem.
- [overleaf-mcp-plus](https://pypi.org/project/overleaf-mcp-plus/) and [mjyoo2/OverleafMCP](https://github.com/mjyoo2/OverleafMCP), for their work on Overleaf tool integration.

## License

[MIT](LICENSE)

## Community

<a href="https://linux.do"><img src="https://cdn3.ldstatic.com/original/4X/d/1/4/d146c68151340881c884d95e0da4acdf369258c6.png" alt="LINUX DO" height="32"></a>
