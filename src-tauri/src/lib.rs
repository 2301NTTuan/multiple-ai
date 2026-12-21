use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tauri::Manager;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChatRequest {
    project_path: String,
    prompt: String,
    providers: Vec<Provider>,
    active_provider_id: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Provider {
    id: String,
    name: String,
    #[serde(default)]
    command: Option<String>,
    config: String,
    enabled: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ChatResponse {
    answer: String,
    provider_id: String,
    provider_name: String,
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

fn session_key(project: &Path, provider_id: &str) -> String {
    let path = project.to_string_lossy().to_string();
    #[cfg(windows)]
    let path = path.to_lowercase();
    format!("{path}\n{provider_id}")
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

#[derive(Debug)]
struct ProviderRun {
    answer: String,
    session_id: String,
}

fn run_provider(
    provider: &Provider,
    project: &Path,
    prompt: &str,
    session_id: Option<&str>,
) -> Result<ProviderRun, String> {
    let command_name = provider
        .command
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("codex");
    let executable = resolve_command(command_name)
        .ok_or_else(|| format!("Không tìm thấy lệnh `{command_name}` trong PATH"))?;
    let config = expand_path(&provider.config);
    if !config.is_dir() {
        return Err(format!(
            "Không tìm thấy thư mục config: {}",
            config.display()
        ));
    }
    let args = if let Some(id) = session_id {
        vec![
            "exec".to_owned(),
            "resume".to_owned(),
            id.to_owned(),
            "--json".to_owned(),
            "-".to_owned(),
        ]
    } else {
        vec![
            "exec".to_owned(),
            "--json".to_owned(),
            "--sandbox".to_owned(),
            "workspace-write".to_owned(),
            "--cd".to_owned(),
            project.to_string_lossy().into_owned(),
            "-".to_owned(),
        ]
    };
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
    process
        .current_dir(project)
        .env("CODEX_HOME", config)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = process
        .spawn()
        .map_err(|error| format!("Không chạy được Codex CLI: {error}"))?;
    child
        .stdin
        .take()
        .ok_or("Không mở được stdin của Codex")?
        .write_all(prompt.as_bytes())
        .map_err(|error| format!("Không gửi được prompt tới Codex: {error}"))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("Không đọc được kết quả Codex: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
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
    let new_session_id = events
        .iter()
        .find(|event| event["type"] == "thread.started")
        .and_then(|event| event["thread_id"].as_str())
        .map(str::to_owned)
        .or_else(|| session_id.map(str::to_owned));
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    let answer = answer.ok_or_else(|| String::from_utf8_lossy(&output.stderr).trim().to_owned())?;
    let session_id = new_session_id.ok_or_else(|| {
        "Codex không trả về session ID; không thể tiếp tục phiên ở lượt sau.".to_owned()
    })?;
    Ok(ProviderRun { answer, session_id })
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
        let start = providers.iter().position(|provider| provider.id == request.active_provider_id).unwrap_or(0);
        let ordered = providers[start..].iter().chain(providers[..start].iter());
        let mut errors = Vec::new();
        for provider in ordered {
            let key = session_key(&project, &provider.id);
            let previous_session = sessions.get(&key).cloned();
            match run_provider(provider, &project, &prompt, previous_session.as_deref()) {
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
                        fallback: provider.id != request.active_provider_id,
                        tried: errors.len() + 1,
                        session_resumed,
                        session_warning,
                    });
                }
                Err(error) => errors.push(format!("{}: {error}", provider.name)),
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
            clear_project_sessions,
            list_project_files,
            read_project_file
        ])
        .run(tauri::generate_context!())
        .expect("error while building MultiAI");
}
