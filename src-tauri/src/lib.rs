use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
use tauri::Manager;

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum AgentKind {
    #[default]
    Codex,
    Claude,
}

impl AgentKind {
    fn command_name(self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChatRequest {
    project_path: String,
    prompt: String,
    providers: Vec<Provider>,
    active_provider_id: String,
    #[serde(default)]
    task_id: String,
}

static ACTIVE_PROCESSES: OnceLock<Mutex<HashMap<String, u32>>> = OnceLock::new();
static CANCELLED_TASKS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn register_active_process(task_id: &str, pid: u32) -> Result<bool, String> {
    if task_id.is_empty() {
        return Ok(true);
    }
    let cancelled = CANCELLED_TASKS
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .map_err(|_| "Cancellation registry is unavailable")?;
    if cancelled.contains(task_id) {
        return Ok(false);
    }
    ACTIVE_PROCESSES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .map_err(|_| "Process registry is unavailable")?
        .insert(task_id.to_owned(), pid);
    Ok(true)
}

#[derive(Debug, Clone, Deserialize)]
struct Provider {
    id: String,
    name: String,
    #[serde(default)]
    command: Option<String>,
    #[serde(default)]
    agent: AgentKind,
    #[serde(default)]
    config: String,
    enabled: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChatResponse {
    answer: String,
    provider_id: String,
    provider_name: String,
    agent: AgentKind,
    fallback: bool,
    tried: usize,
    session_resumed: bool,
    session_warning: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectEntry {
    name: String,
    path: String,
    directory: bool,
    depth: usize,
}

fn collect_entries(
    root: &Path,
    folder: &Path,
    depth: usize,
    entries: &mut Vec<ProjectEntry>,
) -> Result<(), String> {
    if depth > 2 || entries.len() >= 250 {
        return Ok(());
    }
    let mut children = fs::read_dir(folder)
        .map_err(|error| format!("Không đọc được thư mục {}: {error}", folder.display()))?
        .filter_map(Result::ok)
        .collect::<Vec<_>>();
    children.sort_by_key(|entry| {
        (
            !entry.path().is_dir(),
            entry.file_name().to_string_lossy().to_lowercase(),
        )
    });
    for child in children {
        let path = child.path();
        let name = child.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || matches!(
                name.as_str(),
                "node_modules" | "target" | "dist" | "build" | "vendor"
            )
        {
            continue;
        }
        let directory = path.is_dir();
        let relative = path.strip_prefix(root).map_err(|error| error.to_string())?;
        entries.push(ProjectEntry {
            name,
            path: relative.to_string_lossy().replace('\\', "/"),
            directory,
            depth,
        });
        if directory {
            collect_entries(root, &path, depth + 1, entries)?;
        }
        if entries.len() >= 250 {
            break;
        }
    }
    Ok(())
}

#[tauri::command]
async fn list_project_files(project_path: String) -> Result<Vec<ProjectEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = expand_path(&project_path)
            .canonicalize()
            .map_err(|error| error.to_string())?;
        let mut entries = Vec::new();
        collect_entries(&root, &root, 0, &mut entries)?;
        Ok(entries)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn read_project_file(project_path: String, relative_path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = expand_path(&project_path)
            .canonicalize()
            .map_err(|error| error.to_string())?;
        let file = root
            .join(relative_path)
            .canonicalize()
            .map_err(|error| error.to_string())?;
        if !file.starts_with(&root) || !file.is_file() {
            return Err("Đường dẫn file không hợp lệ".into());
        }
        let metadata = fs::metadata(&file).map_err(|error| error.to_string())?;
        if metadata.len() > 1_000_000 {
            return Err("File lớn hơn 1 MB, không mở trong preview".into());
        }
        fs::read_to_string(file)
            .map_err(|error| format!("Không đọc được file dạng văn bản: {error}"))
    })
    .await
    .map_err(|error| error.to_string())?
}

fn expand_path(value: &str) -> PathBuf {
    let home = env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    let expanded = if value == "~" {
        home
    } else if let Some(suffix) = value
        .strip_prefix("~/")
        .or_else(|| value.strip_prefix("~\\"))
    {
        home.join(suffix)
    } else {
        PathBuf::from(
            value
                .replace("%USERPROFILE%", &home.to_string_lossy())
                .replace("$HOME", &home.to_string_lossy()),
        )
    };
    expanded.canonicalize().unwrap_or(expanded)
}

fn resolve_command(command: &str) -> Option<PathBuf> {
    let candidate = PathBuf::from(command);
    if candidate.components().count() > 1 || candidate.is_absolute() {
        return candidate.exists().then_some(candidate);
    }
    let extensions = env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into());
    let extensions = extensions.split(';').collect::<Vec<_>>();
    for directory in env::split_paths(&env::var_os("PATH")?) {
        for extension in &extensions {
            let path = directory.join(format!("{command}{extension}"));
            if path.is_file() {
                return Some(path);
            }
        }
        let plain = directory.join(command);
        if plain.is_file() {
            return Some(plain);
        }
    }
    if command.eq_ignore_ascii_case("claude") {
        if let Some(home) = env::var_os("USERPROFILE").or_else(|| env::var_os("HOME")) {
            let home = PathBuf::from(home);
            for candidate in [
                home.join(".local/bin/claude.exe"),
                home.join(".local/bin/claude"),
            ] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn ps_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

const PROGRESS_TEMPLATE: &str = "# MultiAI project progress\n\n## Goal\nDescribe the project goal here.\n\n## Current status\n- Not started.\n\n## Completed\n- Nothing recorded yet.\n\n## In progress\n- Nothing currently in progress.\n\n## Next steps\n- Review the project and define the next task.\n\n## Decisions and constraints\n- Record important technical decisions and user requirements.\n\n## Validation\n- Record relevant checks and their results.\n";
const MAX_PROGRESS_CONTEXT_CHARS: usize = 6_000;

fn ensure_progress_file(project: &Path) -> Result<String, String> {
    let progress_path = project.join("MULTIAI.md");
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&progress_path)
    {
        Ok(mut file) => file
            .write_all(PROGRESS_TEMPLATE.as_bytes())
            .map_err(|error| format!("Không khởi tạo được MULTIAI.md: {error}"))?,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(format!("Không tạo được MULTIAI.md: {error}")),
    }
    fs::read_to_string(&progress_path)
        .map_err(|error| format!("Không đọc được MULTIAI.md: {error}"))
}

fn session_file(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Không tìm thấy thư mục dữ liệu MultiAI: {error}"))?;
    fs::create_dir_all(&directory)
        .map_err(|error| format!("Không tạo được thư mục dữ liệu MultiAI: {error}"))?;
    Ok(directory.join("project-sessions.json"))
}

fn agent_session_key(project: &Path, provider: &Provider) -> String {
    let path = project.to_string_lossy().to_string();
    #[cfg(windows)]
    let path = path.to_lowercase();
    match provider.agent {
        // Keep the pre-multi-agent key byte-for-byte compatible with saved Codex sessions.
        AgentKind::Codex => format!("{path}\n{}", provider.id),
        AgentKind::Claude => format!("{path}\nclaude:{}", provider.id),
    }
}

fn ordered_providers<'a>(providers: &'a [Provider], active_id: &str) -> Vec<&'a Provider> {
    let start = providers
        .iter()
        .position(|provider| provider.id == active_id)
        .unwrap_or(0);
    providers[start..]
        .iter()
        .chain(providers[..start].iter())
        .collect()
}

fn load_sessions(file: &Path) -> Result<HashMap<String, String>, String> {
    match fs::read_to_string(file) {
        Ok(contents) => serde_json::from_str(&contents)
            .map_err(|error| format!("Không đọc được danh sách Codex session: {error}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(error) => Err(format!("Không đọc được danh sách Codex session: {error}")),
    }
}

fn save_sessions(file: &Path, sessions: &HashMap<String, String>) -> Result<(), String> {
    let contents = serde_json::to_vec_pretty(sessions).map_err(|error| error.to_string())?;
    fs::write(file, contents).map_err(|error| format!("Không lưu được Codex session: {error}"))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AgentStatus {
    provider_id: String,
    installed: bool,
    version: Option<String>,
    authenticated: Option<bool>,
    error: Option<String>,
}

#[tauri::command]
async fn detect_agents(providers: Vec<Provider>) -> Vec<AgentStatus> {
    tauri::async_runtime::spawn_blocking(move || {
        providers
            .into_iter()
            .map(|provider| {
                let command_name = provider
                    .command
                    .as_deref()
                    .filter(|value| !value.trim().is_empty())
                    .unwrap_or(provider.agent.command_name());
                match resolve_command(command_name) {
                    None => AgentStatus {
                        provider_id: provider.id,
                        installed: false,
                        version: None,
                        authenticated: None,
                        error: Some(format!(
                            "{} chưa được cài đặt hoặc không có trong PATH",
                            provider.agent.command_name()
                        )),
                    },
                    Some(path) => {
                        let version = cli_output(
                            &path,
                            &["--version".to_owned()],
                            provider.agent,
                            &provider.config,
                        );
                        let auth_args = if provider.agent == AgentKind::Codex {
                            vec!["login".into(), "status".into()]
                        } else {
                            vec!["auth".into(), "status".into()]
                        };
                        let authenticated =
                            cli_output(&path, &auth_args, provider.agent, &provider.config).map(
                                |output| {
                                    auth_status(
                                        output.status.success(),
                                        &String::from_utf8_lossy(&output.stdout),
                                        &String::from_utf8_lossy(&output.stderr),
                                    )
                                },
                            );
                        match version {
                            Some(output) if output.status.success() => AgentStatus {
                                provider_id: provider.id,
                                installed: true,
                                version: Some(
                                    String::from_utf8_lossy(&output.stdout).trim().to_owned(),
                                ),
                                authenticated,
                                error: None,
                            },
                            Some(_) => AgentStatus {
                                provider_id: provider.id,
                                installed: true,
                                version: None,
                                authenticated,
                                error: Some("Không đọc được phiên bản CLI.".into()),
                            },
                            None => AgentStatus {
                                provider_id: provider.id,
                                installed: true,
                                version: None,
                                authenticated,
                                error: Some("Không chạy được CLI để kiểm tra.".into()),
                            },
                        }
                    }
                }
            })
            .collect::<Vec<_>>()
    })
    .await
    .unwrap_or_default()
}

fn auth_status(success: bool, stdout: &str, stderr: &str) -> bool {
    if !success {
        return false;
    }
    let text = format!("{stdout} {stderr}").to_lowercase();
    !text.contains("not logged in")
        && !text.contains("not authenticated")
        && (text.contains("logged in") || text.contains("authenticated"))
}

fn cli_output(
    executable: &Path,
    args: &[String],
    agent: AgentKind,
    config: &str,
) -> Option<std::process::Output> {
    let mut process = if executable
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd") || ext.eq_ignore_ascii_case("bat"))
    {
        let quoted = args
            .iter()
            .map(|value| ps_quote(value))
            .collect::<Vec<_>>()
            .join(",");
        let script = format!(
            "$ErrorActionPreference='Stop'; $exe={}; $args=@({quoted}); & $exe @args; exit $LASTEXITCODE",
            ps_quote(&executable.to_string_lossy())
        );
        let encoded = base64::engine::general_purpose::STANDARD.encode(
            script
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
        );
        let mut command = Command::new("powershell.exe");
        command.args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &encoded,
        ]);
        command
    } else {
        let mut command = Command::new(executable);
        command.args(args);
        command
    };
    if !config.trim().is_empty() {
        let config = expand_path(config);
        match agent {
            AgentKind::Codex => {
                process.env("CODEX_HOME", config);
            }
            AgentKind::Claude => {
                process.env("CLAUDE_CONFIG_DIR", config);
            }
        }
    }
    process.output().ok()
}

#[tauri::command]
async fn cancel_agent(task_id: String) -> Result<(), String> {
    CANCELLED_TASKS
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .map_err(|_| "Cancellation registry is unavailable")?
        .insert(task_id.clone());
    let pid = ACTIVE_PROCESSES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .map_err(|_| "Process registry is unavailable")?
        .get(&task_id)
        .copied()
        .ok_or_else(|| "Agent request is no longer running".to_owned())?;
    terminate_process(pid)
}

fn terminate_process(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    let status = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .status();
    #[cfg(not(windows))]
    let status = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status();
    match status {
        Ok(status) if status.success() => Ok(()),
        Ok(_) => Err("Không dừng được tiến trình agent.".into()),
        Err(error) => Err(format!("Không gửi được yêu cầu dừng agent: {error}")),
    }
}

fn wait_for_process(
    child: std::process::Child,
    timeout: std::time::Duration,
) -> Result<std::process::Output, String> {
    let pid = child.id();
    let timed_out = Arc::new(AtomicBool::new(false));
    let timed_out_watch = Arc::clone(&timed_out);
    let (done_tx, done_rx) = mpsc::channel();
    let watchdog = std::thread::spawn(move || {
        if done_rx.recv_timeout(timeout).is_err() {
            timed_out_watch.store(true, Ordering::SeqCst);
            let _ = terminate_process(pid);
        }
    });
    let output = child
        .wait_with_output()
        .map_err(|error| format!("Không đọc được kết quả agent: {error}"));
    let _ = done_tx.send(());
    let _ = watchdog.join();
    if timed_out.load(Ordering::SeqCst) {
        return Err(format!(
            "Agent không phản hồi sau {} giây và đã bị dừng.",
            timeout.as_secs()
        ));
    }
    output
}

#[derive(Debug)]
struct ProviderRun {
    answer: String,
    session_id: String,
}

fn provider_args(
    agent: AgentKind,
    project: &Path,
    prompt: &str,
    session_id: Option<&str>,
) -> Vec<String> {
    match agent {
        AgentKind::Codex => {
            let mut args = if let Some(id) = session_id {
                vec![
                    "exec".to_owned(),
                    "resume".to_owned(),
                    id.to_owned(),
                    "--json".to_owned(),
                ]
            } else {
                vec![
                    "exec".to_owned(),
                    "--json".to_owned(),
                    "--sandbox".to_owned(),
                    "workspace-write".to_owned(),
                    "--cd".to_owned(),
                    project.to_string_lossy().into_owned(),
                ]
            };
            args.push("-".to_owned());
            args
        }
        AgentKind::Claude => {
            let mut args = vec![
                "--print".to_owned(),
                "--output-format".to_owned(),
                "json".to_owned(),
            ];
            if let Some(id) = session_id {
                args.extend(["--resume".to_owned(), id.to_owned()]);
            }
            args.push(prompt.to_owned());
            args
        }
    }
}

fn parse_agent_output(
    agent: AgentKind,
    stdout: &str,
    stderr: &str,
    previous_id: Option<&str>,
) -> Result<ProviderRun, String> {
    match agent {
        AgentKind::Codex => {
            let events = stdout
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .collect::<Vec<_>>();
            let answer = events
                .iter()
                .filter(|event| {
                    event["type"] == "item.completed" && event["item"]["type"] == "agent_message"
                })
                .filter_map(|event| event["item"]["text"].as_str().map(str::to_owned))
                .last();
            let session_id = events
                .iter()
                .find(|event| event["type"] == "thread.started")
                .and_then(|event| event["thread_id"].as_str())
                .map(str::to_owned)
                .or_else(|| previous_id.map(str::to_owned));
            let answer = answer.ok_or_else(|| stderr.trim().to_owned())?;
            let session_id = session_id.ok_or_else(|| {
                "Codex không trả về session ID; không thể tiếp tục phiên ở lượt sau.".to_owned()
            })?;
            Ok(ProviderRun { answer, session_id })
        }
        AgentKind::Claude => {
            let response: Value = serde_json::from_str(stdout.trim()).map_err(|_| {
                if stderr.trim().is_empty() {
                    "Claude Code trả về output không phải JSON hợp lệ.".to_owned()
                } else {
                    stderr.trim().to_owned()
                }
            })?;
            if response["is_error"].as_bool().unwrap_or(false) {
                return Err(response["result"]
                    .as_str()
                    .unwrap_or("Claude Code báo request lỗi.")
                    .to_owned());
            }
            let answer = response["result"]
                .as_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| "Claude Code không trả về nội dung phản hồi.".to_owned())?
                .to_owned();
            let session_id = response["session_id"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| previous_id.map(str::to_owned))
                .ok_or_else(|| {
                    "Claude Code không trả về session ID; không thể tiếp tục phiên ở lượt sau."
                        .to_owned()
                })?;
            Ok(ProviderRun { answer, session_id })
        }
    }
}

fn run_provider(
    provider: &Provider,
    project: &Path,
    prompt: &str,
    session_id: Option<&str>,
    task_id: &str,
) -> Result<ProviderRun, String> {
    let command_name = provider
        .command
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(provider.agent.command_name());
    let executable = resolve_command(command_name)
        .ok_or_else(|| format!("Không tìm thấy lệnh `{command_name}` trong PATH"))?;
    let config = (!provider.config.trim().is_empty()).then(|| expand_path(&provider.config));
    if provider.agent == AgentKind::Codex && config.as_ref().is_none_or(|value| !value.is_dir()) {
        return Err(format!(
            "Không tìm thấy thư mục config: {}",
            config.as_ref().map_or_else(
                || "(chưa chọn)".to_owned(),
                |value| value.display().to_string()
            )
        ));
    }
    let args = provider_args(provider.agent, project, prompt, session_id);
    let mut process = if executable
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd") || ext.eq_ignore_ascii_case("bat"))
    {
        let quoted = args
            .iter()
            .map(|argument| ps_quote(argument))
            .collect::<Vec<_>>()
            .join(",");
        let script = format!(
            "$ErrorActionPreference='Stop'; $exe={}; $args=@({quoted}); & $exe @args; exit $LASTEXITCODE",
            ps_quote(&executable.to_string_lossy())
        );
        let encoded = base64::engine::general_purpose::STANDARD.encode(
            script
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
        );
        let mut command = Command::new("powershell.exe");
        command.args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &encoded,
        ]);
        command
    } else {
        let mut command = Command::new(&executable);
        command.args(&args);
        command
    };
    process.current_dir(project);
    if let Some(config) = config {
        match provider.agent {
            AgentKind::Codex => {
                process.env("CODEX_HOME", config);
            }
            AgentKind::Claude => {
                process.env("CLAUDE_CONFIG_DIR", config);
            }
        }
    }
    process
        .stdin(if provider.agent == AgentKind::Codex {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = process
        .spawn()
        .map_err(|error| format!("Không chạy được Codex CLI: {error}"))?;
    if !register_active_process(task_id, child.id())? {
        terminate_process(child.id())?;
        let _ = child.wait();
        return Err("Đã dừng yêu cầu agent theo thao tác của người dùng.".into());
    }
    if provider.agent == AgentKind::Codex {
        child
            .stdin
            .take()
            .ok_or("Không mở được stdin của Codex")?
            .write_all(prompt.as_bytes())
            .map_err(|error| format!("Không gửi được prompt tới Codex: {error}"))?;
    }
    let output_result = wait_for_process(child, std::time::Duration::from_secs(300));
    if !task_id.is_empty() {
        if let Some(registry) = ACTIVE_PROCESSES.get() {
            if let Ok(mut registry) = registry.lock() {
                registry.remove(task_id);
            }
        }
    }
    let output = output_result?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    parse_agent_output(
        provider.agent,
        &stdout,
        &String::from_utf8_lossy(&output.stderr),
        session_id,
    )
}

#[tauri::command]
async fn run_codex(app: tauri::AppHandle, request: ChatRequest) -> Result<ChatResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let project = expand_path(&request.project_path).canonicalize().map_err(|error| format!("Không mở được thư mục project: {error}"))?;
        if !project.is_dir() {
            return Err(format!("Không tìm thấy thư mục project: {}", project.display()));
        }
        if request.prompt.trim().is_empty() {
            return Err("Prompt đang trống".into());
        }
        let providers = request.providers.into_iter().filter(|provider| provider.enabled).collect::<Vec<_>>();
        if providers.is_empty() {
            return Err("Chưa có Codex profile nào được bật".into());
        }
        let progress = ensure_progress_file(&project)?;
        let progress = progress.chars().rev().take(MAX_PROGRESS_CONTEXT_CHARS).collect::<String>().chars().rev().collect::<String>();
        let prompt = format!(
            "Project checkpoint from MULTIAI.md (keep this file concise and update its completed, in-progress, next steps, and decisions sections after meaningful project work):\n{progress}\n\nCurrent user request:\n{}",
            request.prompt.chars().take(5000).collect::<String>()
        );
        let storage = session_file(&app)?;
        let mut sessions = load_sessions(&storage)?;
        let ordered = ordered_providers(&providers, &request.active_provider_id);
        let mut errors = Vec::new();
        for provider in ordered {
            let key = agent_session_key(&project, &provider);
            let previous_session = sessions.get(&key).cloned();
            match run_provider(provider, &project, &prompt, previous_session.as_deref(), &request.task_id) {
                Ok(result) => {
                    let session_resumed = previous_session.as_deref() == Some(result.session_id.as_str());
                    sessions.insert(key, result.session_id);
                    let session_warning = if previous_session.is_some() && !session_resumed {
                        Some("Codex đã tạo session mới; ngữ cảnh được khôi phục từ MULTIAI.md.".to_owned())
                    } else { None };
                    if let Err(error) = save_sessions(&storage, &sessions) {
                        return Ok(ChatResponse {
                            answer: result.answer,
                            provider_id: provider.id.clone(),
                            provider_name: provider.name.clone(),
                            agent: provider.agent,
                            fallback: provider.id != request.active_provider_id,
                            tried: errors.len() + 1,
                            session_resumed,
                            session_warning: Some(error),
                        });
                    }
                    return Ok(ChatResponse {
                        answer: result.answer,
                        provider_id: provider.id.clone(),
                        provider_name: provider.name.clone(),
                        agent: provider.agent,
                        fallback: provider.id != request.active_provider_id,
                        tried: errors.len() + 1,
                        session_resumed,
                        session_warning,
                    });
                }
                Err(error) => {
                    let cancelled = CANCELLED_TASKS.get().and_then(|set| set.lock().ok())
                        .is_some_and(|set| set.contains(&request.task_id));
                    if cancelled {
                        if let Some(set) = CANCELLED_TASKS.get() { if let Ok(mut set) = set.lock() { set.remove(&request.task_id); } }
                        return Err("Đã dừng yêu cầu agent theo thao tác của người dùng.".into());
                    }
                    errors.push(format!("{}: {error}", provider.name));
                },
            }
        }
        Err(format!("Tất cả provider khả dụng đều thất bại.\n{}", errors.join("\n")))
    }).await.map_err(|error| format!("Desktop worker failed: {error}"))?
}

#[tauri::command]
async fn clear_project_sessions(app: tauri::AppHandle, project_path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let project = expand_path(&project_path)
            .canonicalize()
            .map_err(|error| format!("Không mở được thư mục project: {error}"))?;
        let storage = session_file(&app)?;
        let mut sessions = load_sessions(&storage)?;
        let prefix = format!("{}\n", {
            let path = project.to_string_lossy().to_string();
            #[cfg(windows)]
            let path = path.to_lowercase();
            path
        });
        sessions.retain(|key, _| !key.starts_with(&prefix));
        save_sessions(&storage, &sessions)
    })
    .await
    .map_err(|error| error.to_string())?
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            run_codex,
            detect_agents,
            cancel_agent,
            clear_project_sessions,
            list_project_files,
            read_project_file
        ])
        .run(tauri::generate_context!())
        .expect("error while building MultiAI");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn provider(id: &str, agent: AgentKind) -> Provider {
        Provider {
            id: id.into(),
            name: id.into(),
            command: None,
            agent,
            config: String::new(),
            enabled: true,
        }
    }

    #[test]
    fn legacy_profile_defaults_to_codex() {
        let profile: Provider =
            serde_json::from_str(r#"{"id":"old","name":"Old","config":"~/.codex","enabled":true}"#)
                .unwrap();
        assert_eq!(profile.agent, AgentKind::Codex);
    }

    #[test]
    fn session_keys_preserve_codex_and_isolate_claude() {
        let project = Path::new("C:/work/project");
        let codex = agent_session_key(project, &provider("main", AgentKind::Codex));
        let claude = agent_session_key(project, &provider("main", AgentKind::Claude));
        assert!(codex.ends_with("\nmain"));
        assert!(claude.ends_with("\nclaude:main"));
        assert_ne!(codex, claude);
    }

    #[test]
    fn active_agent_starts_first_then_fallback_wraps_by_priority() {
        let providers = [
            provider("codex-primary", AgentKind::Codex),
            provider("claude", AgentKind::Claude),
            provider("codex-secondary", AgentKind::Codex),
        ];
        let ordered = ordered_providers(&providers, "claude");
        assert_eq!(
            ordered
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            ["claude", "codex-secondary", "codex-primary"]
        );
    }

    #[test]
    fn each_adapter_builds_native_arguments() {
        assert_eq!(
            provider_args(AgentKind::Codex, Path::new("/p"), "x", Some("c1")),
            ["exec", "resume", "c1", "--json", "-"]
        );
        assert_eq!(
            provider_args(AgentKind::Claude, Path::new("/p"), "x", Some("a1")),
            ["--print", "--output-format", "json", "--resume", "a1", "x"]
        );
    }

    #[test]
    fn output_parsers_keep_native_session_ids() {
        let codex_events = [
            serde_json::json!({"type":"thread.started","thread_id":"c1"}),
            serde_json::json!({"type":"item.completed","item":{"type":"agent_message","text":"done"}}),
        ];
        let codex = codex_events
            .iter()
            .map(serde_json::Value::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let result = parse_agent_output(AgentKind::Codex, &codex, "", None).unwrap();
        assert_eq!(
            (result.answer.as_str(), result.session_id.as_str()),
            ("done", "c1")
        );
        let claude =
            serde_json::json!({"type":"result","result":"ok","session_id":"a1","is_error":false})
                .to_string();
        let result = parse_agent_output(AgentKind::Claude, &claude, "", None).unwrap();
        assert_eq!(
            (result.answer.as_str(), result.session_id.as_str()),
            ("ok", "a1")
        );
        assert!(parse_agent_output(AgentKind::Claude, "{}", "not authenticated", None).is_err());
    }

    #[test]
    fn authentication_status_does_not_return_or_store_cli_details() {
        assert!(auth_status(true, "Logged in using ChatGPT", ""));
        assert!(!auth_status(true, "Not logged in", ""));
        assert!(!auth_status(false, "Logged in", ""));
    }

    #[test]
    fn session_store_round_trips() {
        let file =
            std::env::temp_dir().join(format!("multiai-sessions-{}.json", std::process::id()));
        let sessions = HashMap::from([("project\nprovider".to_owned(), "session".to_owned())]);
        save_sessions(&file, &sessions).unwrap();
        assert_eq!(load_sessions(&file).unwrap(), sessions);
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn malformed_session_store_is_reported_without_overwriting_it() {
        let file = std::env::temp_dir().join(format!(
            "multiai-invalid-sessions-{}.json",
            std::process::id()
        ));
        fs::write(&file, "not json").unwrap();
        assert!(load_sessions(&file).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "not json");
        fs::remove_file(file).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn cancellation_terminates_mock_process_tree() {
        let mut child = Command::new("cmd.exe")
            .args(["/C", "ping 127.0.0.1 -n 15 > nul"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        terminate_process(child.id()).unwrap();
        for _ in 0..30 {
            if child.try_wait().unwrap().is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = child.kill();
        panic!("mock process did not exit after cancellation");
    }

    #[test]
    fn cancellation_before_process_registration_prevents_late_registration() {
        let task_id = format!("cancel-before-register-{}", std::process::id());
        CANCELLED_TASKS
            .get_or_init(|| Mutex::new(HashSet::new()))
            .lock()
            .unwrap()
            .insert(task_id.clone());

        assert!(!register_active_process(&task_id, 42).unwrap());
        assert!(
            !ACTIVE_PROCESSES
                .get_or_init(|| Mutex::new(HashMap::new()))
                .lock()
                .unwrap()
                .contains_key(&task_id)
        );

        CANCELLED_TASKS
            .get()
            .unwrap()
            .lock()
            .unwrap()
            .remove(&task_id);
    }

    #[cfg(windows)]
    #[test]
    fn mock_cli_timeout_terminates_process_tree() {
        let child = Command::new("cmd.exe")
            .args(["/C", "ping 127.0.0.1 -n 15 > nul"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let result = wait_for_process(child, std::time::Duration::from_millis(100));
        assert!(result.unwrap_err().contains("không phản hồi"));
    }

    #[cfg(windows)]
    #[test]
    fn mock_cli_process_integration_returns_response_and_session() {
        let root = std::env::temp_dir().join(format!("multiai-cli-test-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let script = root.join("mock-codex.cmd");
        fs::write(&script, "@echo off\r\necho {\"type\":\"thread.started\",\"thread_id\":\"mock-thread\"}\r\necho {\"type\":\"item.completed\",\"item\":{\"type\":\"agent_message\",\"text\":\"mock answer\"}}\r\n").unwrap();
        let provider = Provider {
            id: "mock".into(),
            name: "Mock Codex".into(),
            command: Some(script.to_string_lossy().into_owned()),
            agent: AgentKind::Codex,
            config: root.to_string_lossy().into_owned(),
            enabled: true,
        };
        let result = run_provider(&provider, &root, "test prompt", None, "").unwrap();
        assert_eq!(result.answer, "mock answer");
        assert_eq!(result.session_id, "mock-thread");
        fs::remove_dir_all(root).unwrap();
    }
}
