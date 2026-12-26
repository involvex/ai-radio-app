use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

pub struct LocalLlmState {
    pub child: Mutex<Option<tauri_plugin_shell::process::CommandChild>>,
    pub port: u16,
    pub model_path: Mutex<Option<String>>,
}

impl Default for LocalLlmState {
    fn default() -> Self {
        Self {
            child: Mutex::new(None),
            port: 8080,
            model_path: Mutex::new(None),
        }
    }
}

#[tauri::command]
pub async fn start_local_llm(
    app: AppHandle,
    model_path: String,
) -> Result<String, String> {
    eprintln!("[start_local_llm] Starting with model_path={}", model_path);
    let state = app.state::<LocalLlmState>();

    // Check for content:// URIs (Android file picker returns these)
    if is_content_uri(&model_path) {
        return Err(
            "Content URI detected. On Android, please copy the .gguf file to the app's \
             storage directory first, then use the file path instead of the content URI."
                .to_string(),
        );
    }

    stop_local_llm_inner(&state)?;

    let port = state.port;
    let model = model_path.clone();

    // Resolve the llama-server binary path
    let binary_path = match resolve_llama_server_path(&app) {
        Ok(p) => {
            eprintln!("[start_local_llm] Found binary at: {}", p);
            p
        }
        Err(e) => {
            eprintln!("[start_local_llm] Binary resolution failed: {}", e);
            return Err(e);
        }
    };

    let mut sidecar_command = app.shell().command(&binary_path);
    if let Some(parent) = PathBuf::from(&binary_path).parent() {
        sidecar_command = sidecar_command.current_dir(parent);
    }

    let args = vec![
        "--model".to_string(),
        model,
        "--port".to_string(),
        port.to_string(),
        "--host".to_string(),
        "127.0.0.1".to_string(),
        "--ctx-size".to_string(),
        "2048".to_string(),
        "--n-predict".to_string(),
        "1024".to_string(),
        "--no-warmup".to_string(),
    ];

    eprintln!("[start_local_llm] Spawning: {} {:?}", binary_path, args);

    let (mut rx, child) = sidecar_command
        .args(&args)
        .spawn()
        .map_err(|e| {
            let msg = format!("Failed to start sidecar: {}", e);
            eprintln!("[start_local_llm] {}", msg);
            msg
        })?;

    *state.child.lock().unwrap() = Some(child);
    *state.model_path.lock().unwrap() = Some(model_path);

    let url = format!("http://127.0.0.1:{}/health", port);
    let client = reqwest::Client::new();

    // Spawn a monitoring task that listens for Terminated events on the receiver.
    // This covers both startup failures and post-startup crashes.
    let app_monitor = app.clone();
    let monitor_handle = tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let CommandEvent::Terminated(payload) = event {
                let msg = format!(
                    "Sidecar process exited unexpectedly (code: {:?})",
                    payload.code
                );
                app_monitor.emit("local-llm-error", msg.clone()).ok();
                break;
            }
        }
    });

    for _ in 0..30 {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        if let Ok(resp) = client.get(&url).send().await {
            if resp.status().is_success() {
                app.emit("local-llm-ready", ()).ok();
                return Ok(format!("Local LLM started on port {}", port));
            }
        }
    }

    // Startup timed out — abort the monitor and clean up
    monitor_handle.abort();
    Err("Local LLM failed to start within 15 seconds".to_string())
}

fn stop_local_llm_inner(state: &LocalLlmState) -> Result<(), String> {
    if let Some(child) = state.child.lock().unwrap().take() {
        child.kill().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn stop_local_llm(app: AppHandle) -> Result<(), String> {
    let state = app.state::<LocalLlmState>();
    stop_local_llm_inner(&state)?;
    Ok(())
}

#[tauri::command]
pub async fn generate_script_local(
    app: AppHandle,
    topic: String,
    quality: String,
    style: String,
    link_content: Option<String>,
    mode: Option<String>,
) -> Result<String, String> {
    let state = app.state::<LocalLlmState>();
    let port = state.port;

    let system_prompt = build_local_system_prompt(&quality, &style);
    let user_prompt = build_local_user_prompt(&topic, &link_content, &mode);

    let request_body = serde_json::json!({
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ],
        "max_tokens": max_tokens_for_quality(&quality),
        "temperature": temperature_for_quality(&quality),
        "stream": false
    });

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;

    let response = client
        .post(format!("http://127.0.0.1:{}/v1/chat/completions", port))
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("Local LLM request failed: {}", e))?;

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let script = body["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();

    if script.is_empty() {
        return Err("Local LLM returned empty response".to_string());
    }

    Ok(script)
}

fn build_local_system_prompt(quality: &str, style: &str) -> String {
    let duration = match quality {
        "short" => "30 Sekunden",
        "long" => "3 Minuten",
        "chill" => "4 Minuten",
        _ => "90 Sekunden",
    };

    let style_hint = match style {
        "tech" => "Technisch versiert, mit klaren Erklärungen.",
        "casual" => "Locker und ungezwungen, wie unter Freunden.",
        "academic" => "Fachkundig und präzise, aber verständlich.",
        "entertaining" => "Unterhaltsam mit Überraschungsmomenten.",
        "news" => "Nachrichtlich informativ und sachlich.",
        "podcast" => "Podcast-Atmosphäre, persönlich und nahbar.",
        _ => "Locker und verständlich.",
    };

    format!(
        "Du bist ein erfahrener Radio-Moderator für ein Tech- und Infotainment-Radio. \
         Deine Aufgabe ist es, den bereitgestellten Text in einen kurzen, extrem leicht \
         verständlichen Radio-Beitrag (maximal {} Sprechzeit) umzuwandeln.\n\
         {}\n\
         - Nutze kurze Sätze. Keine Schachtelsätze.\n\
         - Verwende rhetorische Fragen und lockere Überleitungen.\n\
         - Antworte ausschließlich mit dem reinen Sprechtext.",
        duration, style_hint
    )
}

fn build_local_user_prompt(
    topic: &str,
    link_content: &Option<String>,
    mode: &Option<String>,
) -> String {
    let mut prompt = match mode.as_deref() {
        Some("deeper") => format!(
            "Gehe vertieft auf das Thema '{}' ein. Erkläre den Kontext, warum es wichtig ist, und nenne konkrete Beispiele.",
            topic
        ),
        _ => format!(
            "Verwandle das following Topic in ein Radioskript: '{}'",
            topic
        ),
    };

    if let Some(content) = link_content {
        prompt.push_str(&format!("\n\nQuelltext (URL-Inhalt):\n{}", content));
    }

    prompt
}

fn max_tokens_for_quality(quality: &str) -> u32 {
    match quality {
        "short" => 200,
        "long" => 800,
        "chill" => 1000,
        _ => 500,
    }
}

fn temperature_for_quality(quality: &str) -> f32 {
    match quality {
        "short" => 0.9,
        "long" => 0.7,
        "chill" => 0.6,
        _ => 0.8,
    }
}

/// Resolves the path to the llama-server binary.
/// During development, looks in src-tauri/binaries/ relative to the workspace root.
fn resolve_llama_server_path(app: &AppHandle) -> Result<String, String> {
    let extension = if cfg!(target_os = "windows") {
        ".exe"
    } else {
        ""
    };

    let binary_name = format!("llama-server{}{}", target_triple_suffix(), extension);

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|dir| dir.to_path_buf()));
    let resource_dir = app.path().resource_dir().ok();

    // Try multiple possible locations
    let mut possible_paths = vec![
        // Development path: src-tauri/binaries/
        PathBuf::from("src-tauri/binaries").join(&binary_name),
        // Relative to current dir
        PathBuf::from("binaries").join(&binary_name),
    ];
    if let Some(dir) = resource_dir {
        possible_paths.push(dir.join("binaries").join(&binary_name));
        possible_paths.push(dir.join(&binary_name));
    }
    if let Some(dir) = exe_dir {
        possible_paths.push(dir.join("binaries").join(&binary_name));
        possible_paths.push(dir.join(&binary_name));
    }

    for path in &possible_paths {
        if path.exists() {
            return path
                .to_str()
                .ok_or("Invalid binary path".to_string())
                .map(|s| s.to_string());
        }
    }

    Err(format!(
        "llama-server binary not found. Looked in: {:?}",
        possible_paths
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect::<Vec<_>>()
    ))
}

/// Returns the target triple suffix for the current platform.
fn target_triple_suffix() -> &'static str {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        "-x86_64-pc-windows-msvc"
    } else if cfg!(all(target_os = "windows", target_arch = "aarch64")) {
        "-aarch64-pc-windows-msvc"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "-x86_64-unknown-linux-gnu"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "-aarch64-unknown-linux-gnu"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "-x86_64-apple-darwin"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "-aarch64-apple-darwin"
    } else if cfg!(target_os = "android") {
        "-aarch64-linux-android"
    } else {
        ""
    }
}

/// Checks if a path is a content URI (Android content:// scheme)
fn is_content_uri(path: &str) -> bool {
    path.starts_with("content://")
}
