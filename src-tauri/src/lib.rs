use serde::{Deserialize, Serialize};
use serde_json::Value;
use base64::Engine;
use std::{
    env,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChatRequest {
    project_path: String,
    prompt: String,
    history: Vec<HistoryEntry>,
    providers: Vec<Provider>,
    active_provider_id: String,
}

#[derive(Debug, Deserialize)]
struct HistoryEntry {
    role: String,
    text: String,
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
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectEntry {
    name: String,
    path: String,
    directory: bool,
    depth: usize,
}

fn collect_entries(root: &Path, folder: &Path, depth: usize, entries: &mut Vec<ProjectEntry>) -> Result<(), String> {
    if depth > 2 || entries.len() >= 250 { return Ok(()); }
    let mut children = fs::read_dir(folder)
        .map_err(|error| format!("Không đọc được thư mục {}: {error}", folder.display()))?
        .filter_map(Result::ok)
        .collect::<Vec<_>>();
    children.sort_by_key(|entry| (!entry.path().is_dir(), entry.file_name().to_string_lossy().to_lowercase()));
    for child in children {
        let path = child.path();
        let name = child.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || matches!(name.as_str(), "node_modules" | "target" | "dist" | "build" | "vendor") { continue; }
        let directory = path.is_dir();
        let relative = path.strip_prefix(root).map_err(|error| error.to_string())?;
        entries.push(ProjectEntry { name, path: relative.to_string_lossy().replace('\\', "/"), directory, depth });
        if directory { collect_entries(root, &path, depth + 1, entries)?; }
        if entries.len() >= 250 { break; }
    }
    Ok(())
}

#[tauri::command]
async fn list_project_files(project_path: String) -> Result<Vec<ProjectEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = expand_path(&project_path).canonicalize().map_err(|error| error.to_string())?;
        let mut entries = Vec::new();
        collect_entries(&root, &root, 0, &mut entries)?;
        Ok(entries)
    }).await.map_err(|error| error.to_string())?
}

#[tauri::command]
async fn read_project_file(project_path: String, relative_path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = expand_path(&project_path).canonicalize().map_err(|error| error.to_string())?;
        let file = root.join(relative_path).canonicalize().map_err(|error| error.to_string())?;
        if !file.starts_with(&root) || !file.is_file() { return Err("Đường dẫn file không hợp lệ".into()); }
        let metadata = fs::metadata(&file).map_err(|error| error.to_string())?;
        if metadata.len() > 1_000_000 { return Err("File lớn hơn 1 MB, không mở trong preview".into()); }
        fs::read_to_string(file).map_err(|error| format!("Không đọc được file dạng văn bản: {error}"))
    }).await.map_err(|error| error.to_string())?
}

fn expand_path(value: &str) -> PathBuf {
    let home = env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    let expanded = if value == "~" {
        home
    } else if let Some(suffix) = value.strip_prefix("~/").or_else(|| value.strip_prefix("~\\")) {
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

fn run_provider(provider: &Provider, project: &Path, prompt: &str) -> Result<String, String> {
    let command_name = provider.command.as_deref().filter(|value| !value.trim().is_empty()).unwrap_or("codex");
    let executable = resolve_command(command_name)
        .ok_or_else(|| format!("Không tìm thấy lệnh `{command_name}` trong PATH"))?;
    let config = expand_path(&provider.config);
    if !config.is_dir() {
        return Err(format!("Không tìm thấy thư mục config: {}", config.display()));
    }
    let mut process = if executable.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("cmd") || ext.eq_ignore_ascii_case("bat")) {
        let script = format!(
            "$ErrorActionPreference='Stop'; $exe={}; $args=@('exec','--json','--sandbox','workspace-write','--cd',{},'-'); & $exe @args; exit $LASTEXITCODE",
            ps_quote(&executable.to_string_lossy()),
            ps_quote(&project.to_string_lossy()),
        );
        let encoded = base64::engine::general_purpose::STANDARD.encode(script.encode_utf16().flat_map(u16::to_le_bytes).collect::<Vec<_>>());
        let mut command = Command::new("powershell.exe");
        command.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded]);
        command
    } else {
        let mut command = Command::new(&executable);
        command.args(["exec", "--json", "--sandbox", "workspace-write", "--cd"]);
        command.arg(project).arg("-");
        command
    };
    process
        .current_dir(project)
        .env("CODEX_HOME", config)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = process.spawn().map_err(|error| format!("Không chạy được Codex CLI: {error}"))?;
    use std::io::Write;
    child.stdin.take().ok_or("Không mở được stdin của Codex")?
        .write_all(prompt.as_bytes())
        .map_err(|error| format!("Không gửi được prompt tới Codex: {error}"))?;
    let output = child.wait_with_output().map_err(|error| format!("Không đọc được kết quả Codex: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let answer = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|event| event["type"] == "item.completed" && event["item"]["type"] == "agent_message")
        .filter_map(|event| event["item"]["text"].as_str().map(str::to_owned))
        .last();
    if output.status.success() {
        answer.ok_or_else(|| String::from_utf8_lossy(&output.stderr).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

#[tauri::command]
async fn run_codex(request: ChatRequest) -> Result<ChatResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let project = expand_path(&request.project_path);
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
        let start = providers.iter().position(|provider| provider.id == request.active_provider_id).unwrap_or(0);
        let ordered = providers[start..].iter().chain(providers[..start].iter());
        let history = request.history.iter().rev().take(10).collect::<Vec<_>>().into_iter().rev();
        let mut transcript = String::new();
        for message in history {
            let role = if message.role == "assistant" { "Assistant" } else { "User" };
            let text = message.text.chars().take(3000).collect::<String>();
            transcript.push_str(&format!("{role}: {text}\n\n"));
        }
        if transcript.chars().count() > 24_000 { transcript = transcript.chars().skip(transcript.chars().count() - 24_000).collect(); }
        let user_prompt = request.prompt.chars().take(5000).collect::<String>();
        let prompt = if transcript.is_empty() { format!("User: {user_prompt}") } else { format!("Conversation so far:\n{transcript}\nUser: {user_prompt}") };
        let mut errors = Vec::new();
        for provider in ordered {
            match run_provider(provider, &project, &prompt) {
                Ok(answer) => return Ok(ChatResponse {
                    answer,
                    provider_id: provider.id.clone(),
                    provider_name: provider.name.clone(),
                    fallback: provider.id != request.active_provider_id,
                    tried: errors.len() + 1,
                }),
                Err(error) => errors.push(format!("{}: {error}", provider.name)),
            }
        }
        Err(format!("Tất cả provider khả dụng đều thất bại.\n{}", errors.join("\n")))
    })
    .await
    .map_err(|error| format!("Desktop worker failed: {error}"))?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![run_codex, list_project_files, read_project_file])
        .run(tauri::generate_context!())
        .expect("error while building MultiAI");
}

