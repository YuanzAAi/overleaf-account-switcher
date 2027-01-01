<p align="center">
  <img src="apps/desktop/src-tauri/icons/128x128@2x.png" alt="MOGA" width="112" height="112">
</p>

<h1 align="center">Make Overleaf Great Again</h1>

<p align="center"><strong>Overleaf Account Switcher · Overleaf 现代工作流</strong></p>
<p align="center">连通 agent，无感换号项目迁移，让大型论文不再困于编译超时。</p>
<p align="center"><strong>简体中文</strong> · <a href="README.en.md">English</a></p>

<p align="center">
  <a href="#development"><img src="https://img.shields.io/badge/Rust-Tauri_2-222222?style=flat-square&amp;logo=rust" alt="Rust + Tauri 2"></a>
  <a href="#download"><img src="https://img.shields.io/badge/Windows-x64-0078D4?style=flat-square" alt="Windows x64"></a>
  <a href="#download"><img src="https://img.shields.io/badge/macOS-arm64_%2F_x64-555555?style=flat-square&amp;logo=apple" alt="macOS arm64 / x64"></a>
  <a href="#docker"><img src="https://img.shields.io/badge/Docker-amd64_%2F_arm64-2496ED?style=flat-square&amp;logo=docker&amp;logoColor=white" alt="Docker amd64 / arm64"></a>
</p>

<p align="center">
  <a href="#about">背景</a> · <a href="#features">功能概览</a> · <a href="#architecture">工作原理</a> ·
  <a href="#download">下载</a> · <a href="#quick-start">快速开始</a> ·
  <a href="#skills">Overleaf Skills</a> · <a href="#docker">Docker</a> · <a href="#structure">项目结构</a>
</p>

<a id="about"></a>

## 当 LaTeX 变得简单

随着LLM 不断发展，LaTeX 排版和编译的技术门槛正在降低。agent 已经能帮我们配置 TeX 环境、修改论文、排查报错，再把源码编译成 PDF。很多时候，你只需要说明想做什么；在获得授权后，agent 还能直接处理本地的文献、实验数据和图片，不必先把材料一份份上传。

而在这之前，Overleaf 曾是很多人的不二之选：

- **不用先配环境。** 不必从安装 TeX Live、MiKTeX 开始，再逐一处理编译引擎、宏包、字体与模板的兼容问题。
- **编译不再全靠自己的电脑。** 编译吃资源，云端处理能减轻本机负担，对配置有限的设备尤其方便。
- **模板与多人实时协作。** 打开现成模板就能写，和合作者在同一个项目里修改、讨论，不用来回传文件、猜哪个才是最终版。

这些优点今天仍然成立。只不过写作流程已经不只在浏览器里了：agent 可以按项目需要配置 pdfLaTeX、XeLaTeX 或 LuaLaTeX，用 latexmk 完成编译，还能结合本地材料直接修改文章。**写 LaTeX 越来越方便，Overleaf 也应该接上这套现代工作流。**

虽然 Overleaf 也有自己的 AI 功能，但当文献、数据和工具都在本地时，来回上传材料、搬运上下文和同步修改，还是很麻烦。Free 计划的编译时限又会让大型项目卡在“编译超时”；想换到另一个有合适权益的账号，项目迁移、协作权限和 agent 凭据也得重新处理。

尽管agent能够很轻易地完成一套latex写作的全流程，但是all in agent离现实还有一定的距离，尤其是一些科研论文的撰写上，最终还是要回到人的手上修改，正是因为如此，overleaf随时 **“可以手动微调改，即时编译，即时看到PDF产物”** 的作用还在，我们真正需要的是一个能在agent撰写和人类接手之间从容转换的工具或桥梁，在overleaf的基础上接入现代的工具流并弥补其大部分不好的地方就足够使其成为这样的工具，让overleaf再次伟大。 **Overleaf Account Switcher 是一个本地优先的 Overleaf 账号与项目工作台。** 通过 [overleaf-skills](https://github.com/YuanzAAi/overleaf-skills)，让 Codex、Claude Code 和 Antigravity 处理本地材料、编辑 Overleaf 项目、调用云端编译并取回 PDF；需要换号时，把项目迁移、浏览器会话与 skills 凭据一起衔接起来。云端协作继续用，agent 也能直接参与，不必再手动来回搬家。

<a id="features"></a>

## 功能概览

| 模块 | 功能 |
| --- | --- |
| 账号管理 | 账号卡片与列表、搜索筛选、批量选择、别名维护、账号密码登录、Cookie 导入、文件导入队列、单文件与多文件导出。 |
| 登录态与凭据 | Cookie 身份核验与恢复、Git token 状态与生成、远端改密优先使用 HTTP，必要时转入浏览器；支持本地密码更新、凭据复制与状态检查。 |
| 无感换号 | 在当前 Chrome 档案中切换账号，校验目标身份，刷新订阅信息；按需联动项目迁移与 skills 凭据同步。 |
| 项目管理 | 按账号独立管理项目，支持搜索与刷新、复制、重命名、ZIP 下载、编译并下载 PDF、归档与回收站；换号前选择迁移项目，保留原有顺序并核验目标访问权限。 |
| Overleaf Skills | 安装、更新与卸载 Codex / Claude Code / Antigravity skills，同步当前账号凭据，让 agent 读写项目、查看 Git 历史、调用云端编译并下载 PDF / 源码 / 日志。 |
| 注册与订阅 | 7 / 21 天试用选项、新号并发注册、逐号填写与一卡一号、reCAPTCHA 与邮箱验证、地址和支付信息填写、老号试用资格检测、计划切换、额外试用与取消续订。 |
| 卡片与地址 | 卡片批量导入、BIN 筛选、新卡 / 已用 / 失败状态、选卡策略、选择导出与批量删除，地址获取、选择与复制。 |
| 任务与运行 | 并发队列、账号任务锁、等待输入、取消与重试、实时日志、代理设置、版本更新、浏览器档案与临时文件清理。 |

### 为什么选择 Overleaf Account Switcher

- **让 agent 直接参与论文工作。** 本地材料、Overleaf 项目和云端 PDF 串成一条流程，减少反复上传与复制粘贴。
- **把换号和项目迁移连起来。** 需要更换有专业版权益的账号时，先处理项目归属与访问权限，再继续写作。
- **浏览器与 skills 使用同一套账号。** 无感换号时按需同步 Cookie 和 Git token，不用分别手动配置。
- **Cookie 失效后继续处理。** 已保存密码的账号优先通过 HTTP 重新登录，复用此前浏览器验证后保存的设备凭据。设备凭据按账号保存在系统密钥库；服务端不再接受凭据或要求 reCAPTCHA 时，转入浏览器完成登录。临时浏览器档案在会话结束后清理。
- **编译时长不再烦恼。** 当你有多个专业版权益的账号的时候，你通过无感换号和项目迁移，能够很好地无缝衔接下一个专业版的账号，从而避免因free号的编译时长受限。

编译时限通常取决于**项目所有者**的计划，仅切换协作者账号不会增加时限。Overleaf Account Switcher 不改变计划权益，试用资格和期限以 Overleaf 实际返回为准。详见 [Overleaf 权益说明](https://docs.overleaf.com/getting-started/free-and-premium-plans/premium-features)。

<p align="center">
  <img src="docs/images/accounts-light.png" alt="账号工作台：计划、有效期、凭据状态、无感换号与运行日志" width="1000">
</p>

获取 Git token 时，本地已有完整令牌且距到期超过 7 天会直接复用；令牌缺失、有效期未知或距到期不超过 7 天时尝试生成新令牌。

### 试用、卡片与并发

银行卡批量导入后，可按 BIN 和状态筛选；注册时按所选范围取卡，并自动获取订阅地址。卡片策略支持“新卡优先，其次已用 / 失败卡”和“只使用新卡”；过期卡不参与选择。

- **7 天与 21 天。** 7 天选项走基础试用流程；21 天选项在基础试用后尝试接受额外 14 天，并核验远端到期时间确实延长。后续确认切换至 Pro annual、取消续订，再保存账号；卡片上的有效期与进度按实际订阅数据计算，不按所选天数写死。
- **新号与老号。** 新号默认单任务，并发时逐号填写别名、邮箱和密码，别名留空使用邮箱前缀。老号保持单任务，可使用已保存账号、账号密码或 Cookie；资格检测结合订阅状态与对应试用计划页面，不把 Free 等同于有试用资格。
- **独立任务。** 每个并发账号都有自己的浏览器会话、进度、日志、验证码输入和取消操作；单个任务失败或关闭浏览器不会取消其他账号的任务。reCAPTCHA 由用户在对应浏览器中完成。
- **一卡一号。** 勾选后，本批次内各账号使用不同卡片，并发数不超过所选 BIN、卡片策略下的有效卡数；未勾选时允许按策略复用卡片。批次结束后释放卡片占用，后续任务仍按卡片当前状态选卡。

支付提交后若取消任务、网络超时或验证未完成，浏览器会保留供手动核对。请确认订阅是否生效、自动续费是否取消，再关闭窗口；此时任务停止不代表远端支付已撤销。

### 项目管理与选择性迁移

每个账号都有独立的项目窗口，按项目名、Owner 和修改时间展示，支持搜索、全选与刷新；复制、重命名、归档等操作完成后会重新读取列表。工作区、归档和回收站分开查看，支持取消归档、恢复项目，以及由所有者确认后的永久删除。

启用换号迁移后，先列出源账号的工作区项目并默认全选，用户可取消部分选择；归档和回收站不进入迁移列表。确认前关闭窗口不会开始换号，确认后只迁移选中项目，保持它们在原列表中的相对顺序。自有项目复制到目标账号，共享项目重新加入并核验访问权限；迁移完成后再切换浏览器，按需同步 skills 凭据。

克隆请求超时或返回服务端错误时，会重查项目清单以确认副本。仍无法确认的项目会报告失败，该任务不再重复克隆；请核对远端结果后再重试换号。

<a id="architecture"></a>

## 工作原理

### 各部分如何连接

<p align="center">
  <img src="docs/images/architecture.png" alt="Overleaf Account Switcher 架构与功能联动" width="1200">
</p>

桌面版和 Docker 共用 `apps/web` 工作台与 Rust 服务。Tauri 负责桌面窗口、托盘、文件对话框和本机服务生命周期；Docker 提供相同的 HTTP API 与 Web UI。界面通过 HTTP 提交操作，通过 SSE 接收任务状态与日志。

服务内按职责组织账号凭据、项目管理与迁移、注册订阅、卡片地址等模块，由 `api` 分派、`runtime` 管理任务。访问 Overleaf 有三条互补通道：`overleaf-api` 复用 Cookie 与 CSRF 处理账号和项目请求；`browser` 通过 CDP 驱动独立 Chrome 完成交互登录、注册和人工验证；扩展桥通过 WebSocket 操作日常 Chrome 档案，只负责无感换号所需的 Cookie、标签页和回执。

`storage` 将账号、卡片、地址等元数据与密码、Cookie、Git token 等敏感字段分开保存，业务记录引用密钥库。桌面数据保存在本机，Docker 数据保存在挂载的数据目录。`overleaf-skills` 是独立的 agent 工具：工作台负责安装与凭据同步，agent 再通过 Cookie 读取和编译项目，通过 Git 提交修改、查看历史；并非由工作台调用 skills 执行业务操作。Chrome 扩展和 agent 均在宿主机运行。

### 后端如何执行任务

上图说明模块与访问通道，下图展开共用任务机制和注册订阅状态机：已有账号操作先核验或恢复会话；注册任务逐步经过验证、支付、订阅确认与收尾。绿色箭头表示注册主线，失败或取消可在任一步骤触发。SSE 全程推送任务状态，不只在结束时更新。

<p align="center">
  <img src="docs/images/backend-workflow.png" alt="后端任务与注册状态机：会话恢复、账号项目操作、人工验证、卡片支付、订阅确认、延期取消、结果保存与独立清理" width="1200">
</p>

- **请求与任务分离。** `runtime/server` 接收请求，`api` 分派操作；`runtime/tasks` 登记账号锁、进度和重试信息。耗时操作在后台执行，SSE 持续把任务快照送回界面。
- **登录态恢复共用一条链路。** `accounts/session` 核验身份，`api/credential_jobs` 优先尝试协议登录，必要时切换浏览器恢复 Cookie；需要 reCAPTCHA 或邮箱验证时等待用户输入，恢复后继续原任务。改密和 Git token 操作也沿用相同的任务入口。
- **注册按状态推进，不以点击成功代替业务成功。** `workflows/registration` 定义步骤，`api/registration` 驱动浏览器并检查实际状态。等待 reCAPTCHA 或邮箱验证码只暂停对应任务；支付后必须确认订阅生效，接受额外试用后核验到期时间，再确认计划切换与取消续订。延期未确认时记录警告，继续取消续订并按实际期限保存，不把预期的 21 天当作结果。
- **换号先迁移、确认回执，再提交当前账号。** `projects/migration` 按需复制或重新加入项目并核验访问；扩展完成写 Cookie、刷新页面和读取有效期后，才写回当前账号。随后刷新订阅，并按需同步 skills。订阅读取或 skills 同步失败会单独提示，不把已经完成的换号伪报为失败。

其他功能复用同一任务与会话基础，但有各自的执行路径：

| 业务 | 执行与状态确认 |
| --- | --- |
| 账号维护 | `accounts/io` 处理导入导出，`api/credential_jobs` 编排登录恢复、改密与 Git token 操作；恢复的 Cookie 先核验身份，再更新保存的凭据。 |
| 项目与下载 | `api/projects` 调用 `overleaf-api` 完成项目读写与云端编译；权限由项目身份决定，编译超时或错误连同可读原因写入任务日志。ZIP / PDF 经内存交给下载端，桌面版仅在确认保存路径后写文件，Web UI 交由浏览器下载。 |
| 注册资源与保存 | `resources` 按 BIN、有效期和策略选卡、获取地址。订阅收尾后提取 Cookie、实际到期时间及按设置需要的 Git token，核验身份和必要资料后再写入账号；并非提交支付后就立即标记完成。 |

账号登录、Git token 和改密的网络等待在提交锁外执行，保存时重新读取最新账号数据并检查会话是否变化；批量订阅检测并发执行。并发注册逐号维护输入、进度与会话；取消浏览器任务时先清理会话，再释放账号锁，整批结束后释放卡片占用。无感换号保持串行，避免多个任务同时修改当前浏览器账号。

<a id="download"></a>

## 下载

从 [GitHub Releases](https://github.com/YuanzAAi/overleaf-account-switcher/releases) 选择对应平台：

| 平台 | 下载文件 | 使用方式 |
| --- | --- | --- |
| Windows x64 | `overleaf-windows-x64.exe` | 直接运行，服务与扩展已内置。 |
| Windows x64 便携包 | `overleaf-windows-x64-portable.zip` | 解压后运行 `overleaf-desktop.exe`，包内另附独立服务与扩展。 |
| macOS Apple Silicon | `overleaf-macos-arm64-portable.zip` | 解压后打开 `.app`。 |
| macOS Intel | `overleaf-macos-x64-portable.zip` | 解压后打开 `.app`。 |
| Docker | `ghcr.io/yuanzaai/overleaf-account-switcher:latest` | 使用 [Docker Compose](#docker)。 |

macOS 首次打开若提示无法验证开发者，可在确认下载来源后，从“系统设置 → 隐私与安全性 → 仍要打开”启动。

<a id="quick-start"></a>

## 快速开始

### 环境准备

- **Windows：** Windows 10 / 11 x64、Google Chrome、[WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。
- **macOS：** Google Chrome，默认安装在 `/Applications`。
- **skills 联动：** 默认已有 Codex、Claude Code 或 Antigravity；Python 3.10+ 和 Git 可从 `PATH` 找到。

预编译包不需要 Rust、Node.js 或本地 TeX 环境。请使用当前稳定版 Chrome；登录和注册会自动创建独立临时浏览器档案，无需自己寻找临时 Chrome 的路径。

### 连接与使用

1. **打开程序。** Windows 运行 EXE，macOS 打开 `.app`。服务启动后，也可在浏览器访问 `http://127.0.0.1:8765/`。
2. **加载扩展。** 在目标 Chrome 档案中打开 `chrome://extensions/`，启用“开发者模式”，选择“加载已解压的扩展程序”，使用应用引导中显示的目录。
3. **添加账号。** 导入账号文件、粘贴 Cookie，或用账号密码登录。遇到 reCAPTCHA 或邮箱验证时，按任务提示完成验证。
4. **连接 agent。** 在“设置运行”中安装所需 skills；根据需要勾选“换号时迁移项目”“同步 skills 账号”，执行无感换号。

<details>
<summary>查看扩展连接引导</summary>

<p align="center">
  <img src="docs/images/extension-setup.png" alt="Chrome 扩展加载与连接检测" width="820">
</p>

单文件 EXE 自动释放扩展，便携版可加载包内的 `chrome_extension`。原目录更新后，重启 Chrome 或在扩展页点“重新加载”即可生效。仅在无痕窗口换号时，需在扩展详情中允许无痕运行，再从顶栏选择无痕窗口。

</details>

关闭桌面窗口会隐藏到托盘，完整退出请使用托盘菜单“退出”。用户数据保存在程序目录之外。

### 更新

在“设置运行 → 应用更新”中检查新版本。桌面端选择“下载并更新”，程序会校验下载内容、替换程序并重启，账号数据保留；请先完成或取消仍在运行的任务。Docker 用户可在同一处复制 Compose 更新命令，在部署目录执行。若使用固定版本镜像，先将 `.env` 中的 `OVERLEAF_IMAGE` 改为页面显示的目标镜像。

<a id="skills"></a>

## Overleaf Skills

[overleaf-skills](https://github.com/YuanzAAi/overleaf-skills) 也可独立使用。Codex、Claude Code 与 Antigravity 共用 Python CLI，各自使用原生的 skills 入口，不需要额外的 MCP 服务或 pip 依赖。

<p align="center">
  <img src="docs/images/skills.png" alt="Codex 与 Claude Code 的 skills 安装和账号同步" width="1000">
</p>

安装并同步账号后，可以直接告诉 agent：

> 用 overleaf-skills 列出我的 Overleaf 项目。先读论文的 main.tex，再结合本地实验结果修改结果章节；给我确认后，提交到 Overleaf，编译并把 PDF 下载回来。

也可以说「把讨论部分的修改作为修订提交」，在 Overleaf 中逐条接受或拒绝。

Cookie 用于读取、修订、编译与下载；直接提交文件和查看历史需要 [Overleaf Git 集成权限](https://docs.overleaf.com/integrations-and-add-ons/git-integration-and-github-synchronization/git-integration) 和 Git token。账号同步需要 Cookie 与 Git token，缺少时会提示并保留原 skills 状态。

同步对后续命令生效。项目复制后 ID 会变化，让 agent 重新列出项目并确认目标即可。

<a id="docker"></a>

## Docker

安装 Docker Engine / Docker Desktop 和 Compose v2，下载本仓库。在根目录创建 `.docker-keyring-password`，写入一行自行生成的强密码，用于持久化密钥库；请妥善备份。

在根目录 `.env` 中设置镜像：

```dotenv
OVERLEAF_IMAGE=ghcr.io/yuanzaai/overleaf-account-switcher:latest
```

```sh
docker compose -f docker/compose.yml pull
docker compose -f docker/compose.yml up -d
```

在宿主机 Chrome 打开 `http://127.0.0.1:8765/`。如需无感换号，从安装引导下载扩展，解压后加载 `chrome_extension` 目录。更新时覆盖原目录，再重新加载扩展。

登录与注册任务使用容器内的独立浏览器。遇到 reCAPTCHA 时，点击任务等待区或“设置运行”中的**打开任务浏览器**完成验证，日常操作仍在 Web UI 中进行。

Compose 挂载宿主机各客户端的原生 skills 和账号状态目录。若已安装的客户端还没有任何 skills，可在 `.env` 中指定 `OVERLEAF_SKILL_CLIENTS=antigravity`（多个用逗号分隔：`codex,claude,antigravity`）。宿主机需有 Python 和 Git，Docker 需有目录读写权限。旧部署请同步更新 `docker/compose.yml`。

<details>
<summary>数据、端口与源码构建</summary>

账号数据保存在 `data` 命名卷，`docker compose down` 保留数据，`down -v` 会删除数据。密钥库密码应与数据卷一起保管。

`OVERLEAF_WEB_PORT` 和 `OVERLEAF_BROWSER_PORT` 可调整 Web UI 与任务浏览器的宿主机端口。浏览器扩展使用 `localhost:9876`，请保持该端口可连接。

默认端口只绑定本机。远程部署请通过 SSH 隧道等受控方式访问，不要将 API 或任务浏览器直接暴露公网。skills 挂载对应 Docker 所在机器，跨机器使用时需在 agent 所在机器配置凭据。

从源码构建：

```sh
docker compose -f docker/compose.yml up -d --build
```

</details>

<a id="faq"></a>

## 常见问题

### Chrome 和 skills 路径要手动配置吗？

标准安装通常不需要。Windows 自动查找当前用户和 Program Files 下的 Chrome，macOS 查找 `/Applications/Google Chrome.app`。Chrome 136 起对默认档案的远程调试限制不影响这里使用的独立临时档案。

<details>
<summary>默认目录与自定义路径</summary>

| 项目 | 默认位置 / 配置 |
| --- | --- |
| Windows 数据 | `%USERPROFILE%/.OverleafAccountSwitcher/data`，临时档案在同级 `tmp` |
| macOS 数据 | `~/.local/share/.OverleafAccountSwitcher/data`，遵循 `XDG_DATA_HOME` |
| 自定义数据 / 临时目录 | `OVERLEAF_SWITCHER_DATA_DIR` / `OVERLEAF_SWITCHER_TMP_DIR` |
| Chrome 可执行文件 | `OVERLEAF_SWITCHER_CHROME_PATH`；macOS 指向 `.app/Contents/MacOS/Google Chrome` |
| Chrome 档案根目录 | `OVERLEAF_SWITCHER_CHROME_USER_DATA_DIR`，指包含 `Local State` 的目录 |
| Codex skills | `~/.codex/skills/overleaf-skills` |
| Claude Code skills | `~/.claude/skills/overleaf-skills` |
| Antigravity skills | `~/.gemini/config/skills/overleaf-skills` |
| skills 状态 / 缓存 | `<agent-home>/overleaf-skills/state.json` / `cache` |

环境变量需在启动程序前设置。skills 安装器在 Windows 调用 `python`，macOS 调用 `python3`；从 Finder 启动时，应确保应用可找到相应命令。

自定义 `OVERLEAF_SKILL_STATE_DIR` 时，应用与 agent 需使用同一目录。显式凭据和 `OVERLEAF_SESSION` / `OVERLEAF_GIT_TOKEN` 环境变量优先于状态文件；换号后仍使用旧账号时，先检查这些设置。

</details>

### 项目迁移会保留哪些内容？

自有项目复制到目标账号；共享项目按权限尝试重新加入，必要时采用复制策略。副本的 ID 会变化，历史、评论和协作关系不一定原样保留，部分迁移路径会启用链接共享或发送邀请。重要项目请先备份，迁移后检查目标内容和权限。

### 如何关闭产品遥测？

首次启动时选择是否开启，之后可在「设置运行 → 产品遥测」随时关闭。开启后，第三方统计服务会收到随机安装标识、系统和应用版本、功能使用情况、任务结果、耗时及错误类别。MOGA 不会自动收集账号信息、凭据、项目内容、路径或原始日志。只有点击「发送反馈」才会提交所选的问题类型和填写的说明。独立的 Overleaf Skills 不发送遥测数据。

### 账号和凭据保存在哪里？

账号密码、Cookie、Git token、卡号与安全码存入系统密钥库，内部 JSON 保存引用。显式导出文件和 skills 的 `state.json` 含有明文凭据，请勿公开或提交到 Git。跨机器迁移使用导出 / 导入，不要只复制内部 JSON。

本项目与 Overleaf 官方无隶属关系。请只操作自己拥有或获得授权的账号和项目，遵守试用资格与支付规则；订阅操作可能产生真实费用。

<a id="structure"></a>

## 项目结构

```text
overleaf-account-switcher/
├── apps/
│   ├── web/               # 账号、项目、注册、资源与设置页面，共用状态、任务日志和主题
│   └── desktop/           # Tauri 窗口、托盘、文件对话框、剪贴板与服务进程管理
├── crates/
│   ├── core/              # 账号、项目、卡片等领域模型与基础规则
│   ├── storage/           # 数据目录、账号与资源持久化、系统密钥库
│   ├── browser/           # Chrome 档案、CDP 自动化、浏览器生命周期与扩展桥
│   ├── overleaf-api/      # Overleaf 会话、凭据、订阅、项目接口与响应解析
│   ├── workflows/         # 注册、订阅和项目迁移的流程定义
│   └── service/           # 本地 API、账号操作、任务编排、并发执行与 skills 联动
├── chrome_extension/      # 浏览器会话操作与 WebSocket 桥接
├── docker/                # 容器环境、Compose 配置与浏览器运行环境
├── scripts/               # Windows 与 macOS 打包脚本
├── docs/                  # 产品截图与工作原理图
├── .github/workflows/     # 自动构建、Release 发布与 Docker 镜像推送
└── Cargo.toml             # Rust 工作区与共用依赖配置
```

<a id="development"></a>

## 开发与构建

Rust 工作区承载业务与服务，Tauri 2 提供桌面窗口、托盘和原生交互，原生 JavaScript / CSS 界面由 esbuild 打包。

需要当前 stable Rust（最低 1.88）、Node.js 22 和 npm。Windows 需 MSVC 与 Visual Studio C++ Build Tools；macOS 需 Xcode Command Line Tools。

```sh
npm --prefix apps/web ci
npm --prefix apps/desktop ci
```

Windows：

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package-desktop.ps1
```

macOS：

```sh
bash scripts/package-macos.sh aarch64-apple-darwin
# Intel: bash scripts/package-macos.sh x86_64-apple-darwin
```

产物位于 `target/desktop-package/`。[构建工作流](.github/workflows/build.yml) 支持手动构建；推送 `v*` 标签会构建并发布桌面产物与 Docker 镜像。

## 致谢

- [Overleaf](https://www.overleaf.com/) 与 TeX / LaTeX 生态。
- [overleaf-mcp-plus](https://pypi.org/project/overleaf-mcp-plus/) 和 [mjyoo2/OverleafMCP](https://github.com/mjyoo2/OverleafMCP)，为 Overleaf 工具集成提供参考。

## License

[MIT](LICENSE)

## 认可社区

<a href="https://linux.do"><img src="https://cdn3.ldstatic.com/original/4X/d/1/4/d146c68151340881c884d95e0da4acdf369258c6.png" alt="LINUX DO" height="32"></a>
