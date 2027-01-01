use crate::models::app_state::CliMeta;
use std::path::{Path, PathBuf};

/// Persist CLI metadata after a GitHub release download/upgrade.
pub fn save_release_meta(version: String, path: &str) -> Result<(), String> {
    let mut meta = load_meta();
    meta.version = Some(version);
    meta.path = Some(path.to_string());
    meta.source = Some("github-release".to_string());
    meta.installed_at = Some(chrono::Utc::now().to_rfc3339());
    save_meta(&meta)
}

/// Directory where the app stores its own copy of the CLI binary.
pub fn cli_dir() -> PathBuf {
    let dir = crate::utils::paths::app_data_dir().join("bin");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Path to the CLI metadata JSON file.
fn meta_path() -> PathBuf {
    crate::utils::paths::app_data_dir().join("cli-meta.json")
}

// ── Meta persistence ───────────────────────────────────────────────

pub fn load_meta() -> CliMeta {
    load_meta_at(&meta_path())
}

pub fn save_meta(meta: &CliMeta) -> Result<(), String> {
    save_meta_at(&meta_path(), meta)
}

/// Change some fields of the saved metadata, re-read just before writing. A caller that
/// awaits between reading and saving must use this, or it writes back a stale snapshot
/// over fields saved meanwhile (e.g. the CLI version onboarding just detected).
pub fn update_meta<R>(change: impl FnOnce(&mut CliMeta) -> R) -> Result<R, String> {
    update_meta_at(&meta_path(), change)
}

/// Serializes `update_meta` calls, so two updates never interleave their read and write.
static META_UPDATE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn update_meta_at<R>(
    path: &std::path::Path,
    change: impl FnOnce(&mut CliMeta) -> R,
) -> Result<R, String> {
    let _guard = META_UPDATE.lock().unwrap_or_else(|e| e.into_inner());
    let mut meta = load_meta_at(path);
    let result = change(&mut meta);
    save_meta_at(path, &meta)?;
    Ok(result)
}

fn load_meta_at(path: &std::path::Path) -> CliMeta {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default()
}

fn save_meta_at(path: &std::path::Path, meta: &CliMeta) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let data = serde_json::to_string_pretty(meta).map_err(|e| format!("Serialize error: {e}"))?;
    crate::utils::fs::write_atomic(path, data.as_bytes()).map_err(|e| format!("Write error: {e}"))
}

// ── CLI detection ──────────────────────────────────────────────────

/// Try to find the `skillshare` binary.
///
/// Search order:
///   1. System PATH (enriched with Homebrew / Cargo / common dirs on macOS)
///   2. Well-known install locations for each platform
///   3. App-managed bin directory (in-app download)
///
/// GUI apps on macOS launched from Finder only inherit a minimal system PATH,
/// so we inject the enriched PATH from `build_env_for_child()` to also cover
/// Homebrew, Cargo, and other common install locations.
pub async fn detect_cli() -> Option<String> {
    let env = crate::utils::env::build_env_for_child();

    // 1. Check PATH via `which` (Unix) or `where` (Windows)
    let find_cmd = if cfg!(target_os = "windows") {
        "where"
    } else {
        "which"
    };
    if let Ok(output) = crate::utils::process::command(find_cmd)
        .arg("skillshare")
        .envs(&env)
        .output()
        .await
    {
        if output.status.success() {
            // `where` on Windows may return multiple lines; take the first
            let path = String::from_utf8_lossy(&output.stdout)
                .lines()
                .next()
                .unwrap_or_default()
                .trim()
                .to_string();
            if !path.is_empty() {
                return Some(path);
            }
        }
    }

    // 2. Check well-known install locations per platform
    //    - curl|sh  → ~/.local/bin/skillshare from the app, or /usr/local/bin/skillshare
    //                 from a terminal with sudo (both covered by PATH above)
    //    - brew     → /opt/homebrew/bin/skillshare (covered by PATH above)
    //    - Windows  → %LOCALAPPDATA%\Programs\skillshare\skillshare.exe
    #[cfg(target_os = "windows")]
    {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let bin = PathBuf::from(local_app_data)
                .join("Programs")
                .join("skillshare")
                .join("skillshare.exe");
            if bin.exists() {
                return Some(bin.to_string_lossy().to_string());
            }
        }
    }

    // 3. Check app-managed bin directory (in-app download)
    let bin_name = if cfg!(target_os = "windows") {
        "skillshare.exe"
    } else {
        "skillshare"
    };
    let bin = cli_dir().join(bin_name);
    if bin.exists() {
        return Some(bin.to_string_lossy().to_string());
    }

    None
}

/// Resolve the CLI's global config directory independently of its skills source.
pub async fn get_global_config_dir(_cli_path: &str) -> Result<String, String> {
    let config_path = crate::utils::paths::global_config_path()?;
    let parent = config_path
        .parent()
        .ok_or_else(|| "Global config path has no parent directory".to_string())?;
    let dir = if parent.as_os_str().is_empty() {
        std::env::current_dir().map_err(|e| format!("Could not get config directory: {e}"))?
    } else {
        parent.to_path_buf()
    };
    Ok(dir.to_string_lossy().into_owned())
}

/// The skills source directory (`source.path` of `skillshare status --json`).
/// The CLI picks project or global mode from `working_dir`, like `sync` does.
pub async fn get_source_dir(cli_path: &str, working_dir: Option<&str>) -> Result<String, String> {
    let output = exec(
        cli_path,
        &["status".to_string(), "--json".to_string()],
        working_dir,
    )
    .await?;

    let status: serde_json::Value = serde_json::from_str(&output)
        .map_err(|e| format!("Failed to parse CLI status JSON: {e}"))?;

    status["source"]["path"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "CLI status JSON missing 'source.path' field".to_string())
}

/// Run `skillshare version` and extract the semver version string.
/// The CLI outputs ASCII art with ANSI codes; we strip those and find the version.
pub async fn get_version(cli_path: &str) -> Result<String, String> {
    let env = crate::utils::env::build_env_for_child();
    let output = crate::utils::process::command(cli_path)
        .arg("version")
        .envs(&env)
        .output()
        .await
        .map_err(|e| format!("Failed to run CLI: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("CLI version failed: {stderr}"));
    }

    let raw = String::from_utf8_lossy(&output.stdout).to_string();
    extract_version(&raw).ok_or_else(|| "Could not parse version from CLI output".to_string())
}

/// Best guess at how the CLI at `path` got there, for when no install was recorded.
fn infer_source(path: &str, app_bin_dir: &std::path::Path) -> &'static str {
    let windows_path = path.to_ascii_lowercase().replace('/', "\\");
    if std::path::Path::new(path).starts_with(app_bin_dir) {
        "github-release"
    } else if path.contains("/Cellar/")
        || path.starts_with("/opt/homebrew/")
        || path.starts_with("/home/linuxbrew/")
    {
        "homebrew"
    } else if windows_path.contains("\\programs\\skillshare\\") {
        "powershell-installer"
    } else {
        "system-path"
    }
}

/// [`infer_source`] on the resolved path, so Homebrew's `/usr/local/bin` symlinks count too.
pub fn guess_source(cli_path: &str) -> String {
    let resolved = std::fs::canonicalize(cli_path)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| cli_path.to_string());
    let app_bin = std::fs::canonicalize(cli_dir()).unwrap_or_else(|_| cli_dir());
    infer_source(&resolved, &app_bin).to_string()
}

/// Modification time of the CLI binary in ms since the Unix epoch.
pub fn binary_modified_ms(cli_path: &str) -> Option<u64> {
    let modified = std::fs::metadata(cli_path).ok()?.modified().ok()?;
    let since_epoch = modified.duration_since(std::time::UNIX_EPOCH).ok()?;
    u64::try_from(since_epoch.as_millis()).ok()
}

/// Whether the cached version must be re-read because the binary changed on disk.
fn needs_version_refresh(meta: &CliMeta, modified_ms: u64) -> bool {
    meta.version.is_none() || meta.binary_modified_ms != Some(modified_ms)
}

/// Re-read and persist the CLI version when the binary changed since it was cached.
/// Upgrades can happen outside the app (web UI, terminal), which leaves the cache stale.
pub async fn refresh_cached_version(meta: &mut CliMeta) -> Result<(), String> {
    let Some(path) = meta.path.clone() else {
        return Ok(());
    };
    let Some(modified_ms) = binary_modified_ms(&path) else {
        return Ok(());
    };
    if !needs_version_refresh(meta, modified_ms) {
        return Ok(());
    }
    let version = get_version(&path).await?;
    meta.version = Some(version.clone());
    meta.binary_modified_ms = Some(modified_ms);
    update_meta(|saved| {
        saved.version = Some(version);
        saved.binary_modified_ms = Some(modified_ms);
    })
}

/// Strip ANSI escape codes (CSI and OSC sequences) from a string.
pub fn strip_ansi(raw: &str) -> String {
    let mut clean = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if let Some(&next) = chars.peek() {
                if next == '[' {
                    // CSI sequence: consume until ASCII letter
                    chars.next();
                    while let Some(&c) = chars.peek() {
                        chars.next();
                        if c.is_ascii_alphabetic() {
                            break;
                        }
                    }
                } else if next == ']' {
                    // OSC sequence: consume until BEL or ST
                    chars.next();
                    while let Some(c) = chars.next() {
                        if c == '\x07' {
                            break;
                        }
                        if c == '\x1b' {
                            chars.next(); // skip backslash in ST
                            break;
                        }
                    }
                }
            }
        } else {
            clean.push(ch);
        }
    }
    clean
}

/// Strip ANSI escape codes and extract a semver version (e.g. "v0.17.6" or "0.17.6").
fn extract_version(raw: &str) -> Option<String> {
    let clean = strip_ansi(raw);

    // Find version pattern: v?MAJOR.MINOR.PATCH
    for word in clean.split_whitespace() {
        let trimmed = word.trim_start_matches('v');
        let parts: Vec<&str> = trimmed.split('.').collect();
        if parts.len() >= 2 && parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit())) {
            return Some(format!("v{trimmed}"));
        }
    }
    None
}

// ── CLI execution ──────────────────────────────────────────────────

/// Execute an arbitrary CLI command and return its stdout.
pub async fn exec(
    cli_path: &str,
    args: &[String],
    working_dir: Option<&str>,
) -> Result<String, String> {
    let env = crate::utils::env::build_env_for_child();
    let mut cmd = crate::utils::process::command(cli_path);
    // A caller that gives up (e.g. Quick Sync's timeout) drops this future; take the CLI with it.
    cmd.args(args).envs(&env).kill_on_drop(true);
    if let Some(dir) = working_dir {
        cmd.current_dir(dir);
    }

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("Failed to exec CLI: {e}"))?;

    if output.status.success() {
        let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(strip_ansi(&raw))
    } else {
        let stderr = strip_ansi(String::from_utf8_lossy(&output.stderr).trim());
        let stdout = strip_ansi(String::from_utf8_lossy(&output.stdout).trim());
        Err(format!(
            "CLI exited with {}: {}",
            output.status,
            if stderr.is_empty() { stdout } else { stderr }
        ))
    }
}

/// Like `exec`, but hands each stdout line to `on_line` while the CLI runs, so a slow
/// command can show where it is.
pub async fn exec_streaming(
    cli_path: &str,
    args: &[String],
    mut on_line: impl FnMut(&str),
) -> Result<String, String> {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt};

    let mut child = crate::utils::process::command(cli_path)
        .args(args)
        .envs(crate::utils::env::build_env_for_child())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("Failed to exec CLI: {e}"))?;
    let mut stderr = child.stderr.take().ok_or("CLI stderr was not captured")?;
    let stderr = tokio::spawn(async move {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text).await;
        text
    });
    let stdout = child.stdout.take().ok_or("CLI stdout was not captured")?;
    let mut lines = tokio::io::BufReader::new(stdout).lines();
    let mut output = String::new();
    while let Ok(Some(raw)) = lines.next_line().await {
        let line = strip_ansi(&raw);
        on_line(&line);
        output.push_str(&line);
        output.push('\n');
    }

    let status = child
        .wait()
        .await
        .map_err(|e| format!("Failed to exec CLI: {e}"))?;
    let output = output.trim().to_string();
    if status.success() {
        return Ok(output);
    }
    let stderr = strip_ansi(stderr.await.unwrap_or_default().trim());
    Err(format!(
        "CLI exited with {status}: {}",
        if stderr.is_empty() { output } else { stderr }
    ))
}

/// The step a line of `skillshare upgrade` output reports, e.g. "Downloading v0.24.1..."
/// from "├─ Downloading v0.24.1...".
pub fn upgrade_step(line: &str) -> Option<&str> {
    let (_, step) = line.split_once("─ ")?;
    Some(step.trim()).filter(|step| !step.is_empty())
}

/// Upgrade the CLI with its own `upgrade` command.
///
/// CLI versions up to v0.39.0 ask GitHub's API for the latest version. When that
/// fails they fall back to the version they cached, and without a newer one they
/// exit 0 unchanged. Cache the version found here for them and try once more.
pub async fn upgrade(cli_path: &str, mut on_line: impl FnMut(&str)) -> Result<(), String> {
    let args = ["upgrade".to_string(), "--force".to_string()];
    let mut output = exec_streaming(cli_path, &args, &mut on_line).await?;
    if upgrade_lookup_failed(&output) {
        let current = get_version(cli_path).await?;
        let (latest, _) = check_latest_release().await?;
        if !super::update_watch::is_newer(&latest, &current) {
            return Ok(());
        }
        cache_latest_version(&crate::utils::paths::cli_cache_dir()?, &latest)?;
        let args = [&args[..], &["--cli".to_string()]].concat();
        output = exec_streaming(cli_path, &args, &mut on_line).await?;
        if upgrade_lookup_failed(&output) {
            return Err(format!(
                "The CLI could not look up {latest} and stayed on {current}."
            ));
        }
    }
    match package_manager_upgrade(&output) {
        Some(instruction) => Err(instruction.to_string()),
        None => Ok(()),
    }
}

/// Whether `upgrade` stopped because it could not look up the latest CLI version.
/// The Skill row can say the same about the skill. Before v0.24 the CLI only said
/// "Skipped (rate limited)".
fn upgrade_lookup_failed(output: &str) -> bool {
    output.lines().any(|line| {
        line.contains("(rate limited)")
            || (line.trim_start().starts_with("CLI ")
                && line.contains("couldn't check for a newer version"))
    })
}

/// What `upgrade` says when it leaves the upgrade to the package manager that
/// installed the CLI, e.g. "v0.38.10 → v0.39.0 available · installed with Nix, ...".
fn package_manager_upgrade(output: &str) -> Option<&str> {
    let line = output
        .lines()
        .find(|l| l.contains(" available · installed "))?;
    Some(line.split_once("CLI").map_or(line, |(_, text)| text).trim())
}

/// Write the version cache `skillshare upgrade` reads when its own lookup fails.
fn cache_latest_version(cache_dir: &Path, tag: &str) -> Result<(), String> {
    let cache = serde_json::json!({
        "last_checked": chrono::Utc::now().to_rfc3339(),
        "latest_version": tag.trim_start_matches('v'),
    });
    std::fs::create_dir_all(cache_dir)
        .and_then(|()| {
            crate::utils::fs::write_atomic(
                &cache_dir.join("version-check.json"),
                cache.to_string().as_bytes(),
            )
        })
        .map_err(|e| format!("Failed to cache the latest CLI version: {e}"))
}

// ── Platform-aware install ─────────────────────────────────────────

/// Event emitted for every line the installer prints.
pub const INSTALL_OUTPUT_EVENT: &str = "cli-install-output";

const INSTALL_SH_URL: &str = "https://raw.githubusercontent.com/runkids/skillshare/main/install.sh";
const INSTALL_PS1_URL: &str =
    "https://raw.githubusercontent.com/runkids/skillshare/main/install.ps1";

#[derive(serde::Serialize)]
pub struct InstallPlatform {
    pub os: &'static str,
    pub arch: &'static str,
    pub brew: bool,
}

#[derive(serde::Serialize, Clone)]
struct InstallOutput {
    stream: &'static str,
    line: String,
}

#[derive(serde::Serialize)]
pub struct InstallResult {
    pub path: String,
    pub version: String,
}

/// Sender used by `cancel_install` to stop the running installer.
static INSTALL_CANCEL: std::sync::Mutex<Option<tokio::sync::oneshot::Sender<()>>> =
    std::sync::Mutex::new(None);

/// How to put the CLI's folder on the user's terminal PATH.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathHint {
    /// The CLI's folder, with the home prefix shown as `~`.
    pub dir: String,
    /// A one-line command that persists the folder on PATH for `shell`.
    pub command: String,
}

/// Build the PATH hint for `cli_dir`, or `None` when the login shell already has it.
fn path_hint_for(cli_dir: &str, home: &str, shell: &str, shell_path: &str) -> Option<PathHint> {
    if shell_path
        .split(':')
        .any(|p| p.trim_end_matches('/') == cli_dir)
    {
        return None;
    }
    let rel = cli_dir.strip_prefix(home).filter(|r| r.starts_with('/'));
    let shown = rel.map_or_else(|| cli_dir.to_string(), |r| format!("~{r}"));
    let expr = rel.map_or_else(|| cli_dir.to_string(), |r| format!("$HOME{r}"));
    let export = |rc: &str| format!(r#"echo 'export PATH="{expr}:$PATH"' >> {rc}"#);
    let command = match shell.rsplit('/').next().unwrap_or(shell) {
        "fish" => format!("fish_add_path {shown}"),
        "zsh" => export("~/.zshrc"),
        "bash" if cfg!(target_os = "macos") => export("~/.bash_profile"),
        "bash" => export("~/.bashrc"),
        _ => export("~/.profile"),
    };
    Some(PathHint {
        dir: shown,
        command,
    })
}

/// PATH as the user's login shell sets it up (GUI apps do not inherit it).
pub async fn login_shell_path(shell: &str) -> Option<String> {
    // Only the AppImage library fix: the child PATH would change what the profile builds on.
    let library_path = crate::utils::env::build_env_for_child()
        .into_iter()
        .filter(|(key, _)| key == "LD_LIBRARY_PATH");
    let run = crate::utils::process::command(shell)
        .envs(library_path)
        .args(["-ilc", "/usr/bin/env"])
        .stdin(std::process::Stdio::null())
        .output();
    let output = tokio::time::timeout(std::time::Duration::from_secs(5), run)
        .await
        .ok()?
        .ok()?;
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("PATH=").map(str::to_string))
}

/// Suggest a PATH fix when the CLI works in the app but not in the user's terminal.
/// Windows installs update PATH themselves, and the app-only copy is meant to stay private.
pub async fn path_hint(cli_path: &str) -> Option<PathHint> {
    if cfg!(target_os = "windows") {
        return None;
    }
    let dir = std::path::Path::new(cli_path).parent()?;
    if dir.starts_with(crate::utils::paths::app_data_dir()) {
        return None;
    }
    let shell = std::env::var("SHELL").ok()?;
    let shell_path = login_shell_path(&shell).await?;
    let home = dirs::home_dir()?;
    path_hint_for(
        &dir.to_string_lossy(),
        &home.to_string_lossy(),
        &shell,
        &shell_path,
    )
}

/// Whether the user can run the CLI from a terminal, and what to do if not.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalAccess {
    /// The CLI is the app's own copy and nothing on the terminal side points at it yet.
    pub needs_link: bool,
    /// `~/.local/bin/skillshare` links to the app's copy.
    pub linked: bool,
    /// The folder the terminal would use is not on the login shell's PATH.
    pub path_hint: Option<PathHint>,
}

/// Where the app links its own CLI copy so terminals can run it.
fn terminal_link_path() -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join(".local/bin/skillshare"))
}

fn links_to(link: &std::path::Path, target: &std::path::Path) -> bool {
    std::fs::read_link(link).is_ok_and(|dest| dest == target)
}

pub async fn terminal_access(cli_path: &str) -> TerminalAccess {
    if cfg!(target_os = "windows") {
        return TerminalAccess::default();
    }
    let target = std::path::Path::new(cli_path);
    if !target.starts_with(crate::utils::paths::app_data_dir()) {
        return TerminalAccess {
            path_hint: path_hint(cli_path).await,
            ..TerminalAccess::default()
        };
    }
    match terminal_link_path().filter(|link| links_to(link, target)) {
        Some(link) => TerminalAccess {
            linked: true,
            path_hint: path_hint(&link.to_string_lossy()).await,
            ..TerminalAccess::default()
        },
        None => TerminalAccess {
            needs_link: true,
            ..TerminalAccess::default()
        },
    }
}

/// Symlink `link` to `cli_path`. Only an old link to the app's copy or a dangling link is
/// replaced; a real file or a link to another CLI belongs to the user and is left alone.
#[cfg(unix)]
fn link_cli_at(
    cli_path: &str,
    link: &std::path::Path,
    app_dir: &std::path::Path,
) -> Result<(), String> {
    if let Ok(meta) = std::fs::symlink_metadata(link) {
        let replaceable = meta.file_type().is_symlink()
            && std::fs::read_link(link)
                .is_ok_and(|dest| dest.starts_with(app_dir) || !dest.exists());
        if !replaceable {
            return Err(format!(
                "{} already exists. Remove it first if you want the app's copy there.",
                link.display()
            ));
        }
        std::fs::remove_file(link)
            .map_err(|e| format!("Could not replace {}: {e}", link.display()))?;
    }
    if let Some(dir) = link.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    }
    std::os::unix::fs::symlink(cli_path, link)
        .map_err(|e| format!("Could not create {}: {e}", link.display()))
}

/// Make the app's CLI copy runnable from a terminal via `~/.local/bin/skillshare`.
pub fn link_for_terminal(cli_path: &str) -> Result<(), String> {
    #[cfg(unix)]
    {
        let link = terminal_link_path().ok_or("Home folder not found")?;
        link_cli_at(cli_path, &link, &crate::utils::paths::app_data_dir())
    }
    #[cfg(not(unix))]
    {
        let _ = cli_path;
        Err("Linking the CLI for the terminal is not supported on Windows".to_string())
    }
}

/// OS, CPU architecture and whether Homebrew is on the (enriched) PATH.
pub async fn detect_install_platform() -> InstallPlatform {
    let os = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "macos"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    };

    let brew = !cfg!(target_os = "windows")
        && crate::utils::process::command("which")
            .arg("brew")
            .envs(crate::utils::env::build_env_for_child())
            .output()
            .await
            .map(|o| o.status.success())
            .unwrap_or(false);

    InstallPlatform { os, arch, brew }
}

/// Program and arguments for an install method.
///
/// The unix script installs into `~/.local/bin` (on the enriched PATH) because the
/// default `/usr/local/bin` needs `sudo`, which cannot prompt inside the app.
fn install_invocation(method: &str) -> Result<(&'static str, Vec<String>), String> {
    match method {
        "brew" if !cfg!(target_os = "windows") => {
            Ok(("sh", vec!["-c".into(), "brew install skillshare".into()]))
        }
        "script" if !cfg!(target_os = "windows") => Ok((
            "sh",
            vec![
                "-c".into(),
                format!(
                    "mkdir -p \"$HOME/.local/bin\" && curl -fsSL {INSTALL_SH_URL} | INSTALL_DIR=\"$HOME/.local/bin\" sh"
                ),
            ],
        )),
        "powershell" if cfg!(target_os = "windows") => Ok((
            "powershell",
            vec![
                "-NoProfile".into(),
                "-ExecutionPolicy".into(),
                "Bypass".into(),
                "-Command".into(),
                format!("irm {INSTALL_PS1_URL} | iex"),
            ],
        )),
        other => Err(format!("Install method '{other}' is not supported on this platform")),
    }
}

/// Forward each line of `reader` to the frontend; returns the last non-empty line.
async fn forward_lines<R>(app: tauri::AppHandle, stream: &'static str, reader: R) -> Option<String>
where
    R: tokio::io::AsyncRead + Unpin,
{
    use tauri::Emitter;
    use tokio::io::AsyncBufReadExt;

    let mut lines = tokio::io::BufReader::new(reader).lines();
    let mut last = None;
    loop {
        match lines.next_line().await {
            Ok(Some(raw)) => {
                let line = strip_ansi(&raw);
                if !line.trim().is_empty() {
                    last = Some(line.clone());
                }
                if let Err(e) = app.emit(INSTALL_OUTPUT_EVENT, InstallOutput { stream, line }) {
                    log::warn!("Failed to emit installer output: {e}");
                }
            }
            Ok(None) => break,
            Err(e) => {
                log::warn!("Failed to read installer {stream}: {e}");
                break;
            }
        }
    }
    last
}

/// Run the installer for `method`, streaming output, then verify the CLI with `version`.
pub async fn install_cli(app: tauri::AppHandle, method: &str) -> Result<InstallResult, String> {
    let (program, args) = install_invocation(method)?;
    let mut cmd = crate::utils::process::command(program);
    cmd.args(&args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    if !cfg!(target_os = "windows") {
        // The enriched PATH is unix-style; Windows keeps its own environment.
        cmd.envs(crate::utils::env::build_env_for_child());
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start the {method} installer: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or("Installer stdout was not captured")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("Installer stderr was not captured")?;
    let out_task = tokio::spawn(forward_lines(app.clone(), "stdout", stdout));
    let err_task = tokio::spawn(forward_lines(app, "stderr", stderr));

    let (cancel_tx, cancel_rx) = tokio::sync::oneshot::channel();
    set_cancel_sender(Some(cancel_tx))?;

    let status = tokio::select! {
        status = child.wait() => Some(status),
        _ = cancel_rx => None,
    };
    set_cancel_sender(None)?;

    let Some(status) = status else {
        child
            .kill()
            .await
            .map_err(|e| format!("Failed to stop the installer: {e}"))?;
        return Err("Installation cancelled".to_string());
    };

    let status = status.map_err(|e| format!("Failed to wait for the installer: {e}"))?;
    let last_out = out_task
        .await
        .map_err(|e| format!("Installer output task failed: {e}"))?;
    let last_err = err_task
        .await
        .map_err(|e| format!("Installer output task failed: {e}"))?;
    if !status.success() {
        let detail = last_err.or(last_out).unwrap_or_default();
        return Err(format!("Installer exited with {status}: {detail}"));
    }

    let path = detect_cli()
        .await
        .ok_or("Installer finished but the skillshare binary was not found on PATH")?;
    let version = get_version(&path).await?;

    let mut meta = load_meta();
    meta.version = Some(version.clone());
    meta.path = Some(path.clone());
    meta.source = Some(format!("install-{method}"));
    meta.installed_at = Some(chrono::Utc::now().to_rfc3339());
    save_meta(&meta)?;

    Ok(InstallResult { path, version })
}

fn set_cancel_sender(tx: Option<tokio::sync::oneshot::Sender<()>>) -> Result<(), String> {
    let mut guard = INSTALL_CANCEL
        .lock()
        .map_err(|e| format!("Install state lock poisoned: {e}"))?;
    *guard = tx;
    Ok(())
}

/// Stop the running installer. Returns false when none is running.
pub fn cancel_install() -> Result<bool, String> {
    let mut guard = INSTALL_CANCEL
        .lock()
        .map_err(|e| format!("Install state lock poisoned: {e}"))?;
    Ok(guard.take().is_some_and(|tx| tx.send(()).is_ok()))
}

// ── Release checking & download ────────────────────────────────────

const LATEST_RELEASE_URL: &str = "https://github.com/runkids/skillshare/releases/latest";

/// Returns (version_tag, download_url) for the latest GitHub release. GitHub
/// redirects this page to the release's tag. The API would answer too, but it
/// allows a network only 60 anonymous requests an hour.
pub async fn check_latest_release() -> Result<(String, String), String> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {e}"))?;
    let resp = client
        .get(LATEST_RELEASE_URL)
        .header("User-Agent", "skillshare-app")
        .send()
        .await
        .map_err(|e| format!("HTTP request failed: {e}"))?;
    let tag = resp
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|location| release_tag(location.to_str().ok()?))
        .ok_or_else(|| format!("GitHub returned status {} without a release", resp.status()))?;
    Ok((tag.to_string(), release_asset_url(tag)))
}

/// The tag in a release page URL, e.g. "v0.39.0" from ".../releases/tag/v0.39.0".
fn release_tag(location: &str) -> Option<&str> {
    let (_, tag) = location.split_once("/releases/tag/")?;
    (tag.starts_with('v') && !tag.contains(['/', '?', '#'])).then_some(tag)
}

/// The CLI archive a release publishes for this platform.
fn release_asset_url(tag: &str) -> String {
    let arch = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "amd64"
    };
    let (os, ext) = if cfg!(target_os = "windows") {
        ("windows", "zip")
    } else if cfg!(target_os = "linux") {
        ("linux", "tar.gz")
    } else {
        ("darwin", "tar.gz")
    };
    let version = tag.trim_start_matches('v');
    format!("https://github.com/runkids/skillshare/releases/download/{tag}/skillshare_{version}_{os}_{arch}.{ext}")
}

/// Fail unless `bytes` hash to the SHA-256 that `checksums` (one
/// "<hex>  <file>" line per release asset) lists for `asset`. An asset the
/// file does not list fails too.
fn verify_sha256(checksums: &str, asset: &str, bytes: &[u8]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let expected = checksums
        .lines()
        .find_map(|line| {
            let (hash, name) = line.split_once(char::is_whitespace)?;
            (name.trim() == asset).then_some(hash)
        })
        .ok_or_else(|| format!("checksums.txt has no entry for {asset}"))?;
    let actual = format!("{:x}", Sha256::digest(bytes));
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(format!(
            "Checksum mismatch for {asset}: expected {expected}, got {actual}"
        ));
    }
    Ok(())
}

/// Check a downloaded release asset against the `checksums.txt` published in
/// the same release.
async fn verify_release_download(
    client: &reqwest::Client,
    asset_url: &str,
    bytes: &[u8],
) -> Result<(), String> {
    let (release_url, asset) = asset_url
        .rsplit_once('/')
        .ok_or_else(|| format!("Cannot find the release checksums for {asset_url}"))?;
    let resp = client
        .get(format!("{release_url}/checksums.txt"))
        .header("User-Agent", "skillshare-app")
        .send()
        .await
        .map_err(|e| format!("Checksum download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Checksum download returned status {}",
            resp.status()
        ));
    }
    let checksums = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read checksums: {e}"))?;
    verify_sha256(&checksums, asset, bytes)
}

/// Download the CLI tarball, extract it, and install to the app bin dir.
/// Returns the path to the installed binary.
pub async fn download_cli(url: &str) -> Result<String, String> {
    let bin_dir = cli_dir();
    let tmp_dir = bin_dir.join("_tmp_download");

    // Clean up any previous partial download
    if tmp_dir.exists() {
        std::fs::remove_dir_all(&tmp_dir).ok();
    }
    std::fs::create_dir_all(&tmp_dir).map_err(|e| format!("Failed to create temp dir: {e}"))?;

    // Download tarball
    let client = reqwest::Client::new();
    let resp = client
        .get(url)
        .header("User-Agent", "skillshare-app")
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        std::fs::remove_dir_all(&tmp_dir).ok();
        return Err(format!("Download returned status {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed to read download body: {e}"))?;

    // Nothing from the archive is unpacked or run until it matches the release.
    if let Err(e) = verify_release_download(&client, url, &bytes).await {
        std::fs::remove_dir_all(&tmp_dir).ok();
        return Err(e);
    }

    let archive_name = if cfg!(target_os = "windows") {
        "skillshare.zip"
    } else {
        "skillshare.tar.gz"
    };
    let archive_path = tmp_dir.join(archive_name);
    std::fs::write(&archive_path, &bytes).map_err(|e| {
        std::fs::remove_dir_all(&tmp_dir).ok();
        format!("Failed to write archive: {e}")
    })?;

    // Extract
    #[cfg(target_os = "windows")]
    {
        let extract_status = crate::utils::process::command("powershell")
            .args([
                "-Command",
                &format!(
                    "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                    archive_path.display(),
                    tmp_dir.display()
                ),
            ])
            .status()
            .await
            .map_err(|e| {
                std::fs::remove_dir_all(&tmp_dir).ok();
                format!("Failed to run PowerShell extract: {e}")
            })?;
        if !extract_status.success() {
            std::fs::remove_dir_all(&tmp_dir).ok();
            return Err("ZIP extraction failed".to_string());
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let extract_status = crate::utils::process::command("tar")
            .envs(crate::utils::env::build_env_for_child())
            .args(["xzf", archive_name])
            .current_dir(&tmp_dir)
            .status()
            .await
            .map_err(|e| {
                std::fs::remove_dir_all(&tmp_dir).ok();
                format!("Failed to run tar: {e}")
            })?;
        if !extract_status.success() {
            std::fs::remove_dir_all(&tmp_dir).ok();
            return Err("tar extraction failed".to_string());
        }
    }

    // Move extracted binary to bin dir
    let bin_name = if cfg!(target_os = "windows") {
        "skillshare.exe"
    } else {
        "skillshare"
    };
    let extracted = tmp_dir.join(bin_name);
    let dest = bin_dir.join(bin_name);

    if !extracted.exists() {
        std::fs::remove_dir_all(&tmp_dir).ok();
        return Err("Extracted binary not found in tarball".to_string());
    }

    // Remove old binary if present
    if dest.exists() {
        std::fs::remove_file(&dest).ok();
    }

    std::fs::rename(&extracted, &dest).map_err(|e| {
        std::fs::remove_dir_all(&tmp_dir).ok();
        format!("Failed to move binary: {e}")
    })?;

    // chmod +x
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let perms = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(&dest, perms)
            .map_err(|e| format!("Failed to set permissions: {e}"))?;
    }

    // Clean up temp dir
    std::fs::remove_dir_all(&tmp_dir).ok();

    Ok(dest.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    // SHA-256 of "abc".
    const CHECKSUMS: &str = "\
1111111111111111111111111111111111111111111111111111111111111111  skillshare_0.30.8_darwin_arm64.tar.gz
BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD  skillshare_0.30.8_windows_amd64.zip
";

    #[test]
    fn verify_sha256_accepts_the_listed_hash() {
        assert_eq!(
            verify_sha256(CHECKSUMS, "skillshare_0.30.8_windows_amd64.zip", b"abc"),
            Ok(())
        );
    }

    #[test]
    fn verify_sha256_rejects_other_bytes() {
        let result = verify_sha256(CHECKSUMS, "skillshare_0.30.8_windows_amd64.zip", b"abd");
        assert!(
            matches!(&result, Err(e) if e.starts_with("Checksum mismatch")),
            "{result:?}"
        );
    }

    #[test]
    fn verify_sha256_rejects_an_unlisted_asset() {
        assert_eq!(
            verify_sha256(CHECKSUMS, "skillshare_0.30.8_linux_amd64.tar.gz", b"abc"),
            Err("checksums.txt has no entry for skillshare_0.30.8_linux_amd64.tar.gz".to_string())
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn global_config_dir_does_not_follow_custom_skills_source() {
        const MARKER: &str = "SKILLSHARE_TEST_CONFIG_DIR";
        if let Ok(root) = std::env::var(MARKER) {
            let root = std::path::Path::new(&root);
            let actual = get_global_config_dir(&root.join("skillshare").to_string_lossy()).await;
            assert_eq!(
                actual,
                Ok(root.join("config").to_string_lossy().into_owned())
            );
            return;
        }

        // Isolate config overrides from other tests and the user's real CLI config.
        use std::os::unix::fs::PermissionsExt;
        let root = std::env::temp_dir().join(format!("ss-config-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("config"))
            .unwrap_or_else(|err| panic!("create config fixture: {err}"));
        let config = root.join("config/custom.yaml");
        std::fs::write(&config, "sources:\n  skills: /repos/custom-skills\n")
            .unwrap_or_else(|err| panic!("write config fixture: {err}"));
        let cli = root.join("skillshare");
        std::fs::write(
            &cli,
            "#!/bin/sh\nprintf '%s\\n' '{\"source\":{\"path\":\"/repos/custom-skills\"}}'\n",
        )
        .unwrap_or_else(|err| panic!("write CLI fixture: {err}"));
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|err| panic!("make CLI fixture executable: {err}"));

        let output = std::process::Command::new(
            std::env::current_exe().unwrap_or_else(|err| panic!("test executable: {err}")),
        )
        .args([
            "--exact",
            "services::cli_manager::tests::global_config_dir_does_not_follow_custom_skills_source",
            "--nocapture",
        ])
        .env(MARKER, &root)
        .env("SKILLSHARE_CONFIG", &config)
        .output()
        .unwrap_or_else(|err| panic!("spawn isolated test: {err}"));
        std::fs::remove_dir_all(&root).ok();
        assert!(
            output.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn an_update_keeps_fields_saved_after_the_callers_snapshot() -> Result<(), String> {
        let path = std::env::temp_dir().join(format!("cli-meta-{}.json", uuid::Uuid::new_v4()));
        let snapshot = load_meta_at(&path);
        // Onboarding saves the detected CLI while a slow update check is still running.
        let detected = CliMeta {
            version: Some("0.28.2".into()),
            path: Some("/opt/homebrew/bin/skillshare".into()),
            ..CliMeta::default()
        };
        save_meta_at(&path, &detected)?;

        update_meta_at(&path, |meta| meta.last_update_check = Some("now".into()))?;
        let saved = load_meta_at(&path);
        std::fs::remove_file(&path).ok();

        assert_eq!(snapshot.version, None);
        assert_eq!(
            (saved.version, saved.path, saved.last_update_check),
            (detected.version, detected.path, Some("now".into()))
        );
        Ok(())
    }

    #[test]
    fn release_tag_comes_from_the_redirect() {
        let base = "https://github.com/runkids/skillshare/releases";
        assert_eq!(release_tag(&format!("{base}/tag/v0.39.0")), Some("v0.39.0"));
        assert_eq!(release_tag(base), None);
        assert_eq!(release_tag("https://github.com/login?return_to=x"), None);
    }

    #[test]
    fn release_asset_is_named_like_the_published_archive() {
        let url = release_asset_url("v0.39.0");
        assert!(url.starts_with(
            "https://github.com/runkids/skillshare/releases/download/v0.39.0/skillshare_0.39.0_"
        ));
    }

    #[test]
    fn failed_lookup_is_read_from_the_cli_row_only() {
        for (output, failed) in [
            ("├─ Skipped (rate limited)", true),
            (
                "  CLI       v0.38.10 · couldn't check for a newer version (rate limited)",
                true,
            ),
            ("  CLI       v0.40.0 · couldn't check for a newer version", true),
            (
                "✓ CLI       v0.39.0, already up to date\n  Skill     v0.39.0 · couldn't check for a newer version (network unavailable)",
                false,
            ),
        ] {
            assert_eq!(upgrade_lookup_failed(output), failed, "{output}");
        }
    }

    #[test]
    fn package_manager_upgrade_keeps_what_the_cli_says() {
        let refused = "! CLI       v0.38.10 → v0.39.0 available · installed with Nix, update it";
        assert_eq!(
            package_manager_upgrade(refused),
            Some("v0.38.10 → v0.39.0 available · installed with Nix, update it")
        );
        assert_eq!(
            package_manager_upgrade("✓ CLI       v0.38.10 → v0.39.0"),
            None
        );
    }

    #[test]
    fn cached_version_is_readable_by_the_cli() {
        let dir = std::env::temp_dir().join(format!("ss-cache-{}", uuid::Uuid::new_v4()));
        let written = cache_latest_version(&dir, "v0.39.0");
        let cache = std::fs::read(dir.join("version-check.json")).unwrap_or_default();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(written, Ok(()));
        let cache: serde_json::Value = serde_json::from_slice(&cache).unwrap_or_default();
        assert_eq!(cache["latest_version"], "0.39.0");
        assert!(cache["last_checked"]
            .as_str()
            .is_some_and(|t| chrono::DateTime::parse_from_rfc3339(t).is_ok()));
    }

    #[test]
    fn upgrade_step_reads_tree_lines_only() {
        assert_eq!(
            upgrade_step("├─ Downloading v0.24.1..."),
            Some("Downloading v0.24.1...")
        );
        assert_eq!(
            upgrade_step("└─ UI assets cached (23.6s)"),
            Some("UI assets cached (23.6s)")
        );
        assert_eq!(upgrade_step("▶  CLI  v0.23.5"), None);
        assert_eq!(upgrade_step("│"), None);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn exec_kills_the_cli_when_the_caller_times_out() {
        let marker = std::env::temp_dir().join(format!("exec-timeout-{}", std::process::id()));
        let _ = std::fs::remove_file(&marker);
        let script = format!("sleep 1; touch '{}'", marker.display());
        let args = ["-c".to_string(), script];

        let timed_out = tokio::time::timeout(
            std::time::Duration::from_millis(100),
            exec("sh", &args, None),
        )
        .await;
        tokio::time::sleep(std::time::Duration::from_millis(1500)).await;

        assert!(timed_out.is_err() && !marker.exists());
    }

    #[test]
    fn no_path_hint_when_login_shell_already_has_the_folder() {
        let hint = path_hint_for("/h/.local/bin", "/h", "/bin/zsh", "/usr/bin:/h/.local/bin/");
        assert_eq!(hint, None);
    }

    #[test]
    fn zsh_hint_appends_home_relative_export_to_zshrc() {
        let hint = path_hint_for("/h/.local/bin", "/h", "/bin/zsh", "/usr/bin");
        assert_eq!(
            hint.map(|h| h.command).as_deref(),
            Some(r#"echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.zshrc"#)
        );
    }

    #[test]
    fn fish_hint_uses_fish_add_path() {
        let hint = path_hint_for("/h/.local/bin", "/h", "/usr/local/bin/fish", "/usr/bin");
        assert_eq!(
            hint.map(|h| h.command).as_deref(),
            Some("fish_add_path ~/.local/bin")
        );
    }

    fn meta_with(version: Option<&str>, modified_ms: Option<u64>) -> CliMeta {
        CliMeta {
            version: version.map(str::to_string),
            binary_modified_ms: modified_ms,
            ..CliMeta::default()
        }
    }

    #[test]
    fn keeps_cached_version_while_binary_is_unchanged() {
        let meta = meta_with(Some("v0.22.2"), Some(10));
        assert!(!needs_version_refresh(&meta, 10));
    }

    #[test]
    fn rereads_version_after_binary_was_replaced() {
        let meta = meta_with(Some("v0.22.2"), Some(10));
        assert!(needs_version_refresh(&meta, 20));
    }

    #[test]
    fn rereads_version_when_nothing_is_cached() {
        assert!(needs_version_refresh(&meta_with(None, Some(10)), 10));
    }

    /// A fresh scratch folder holding `app/skillshare` (the app's copy) and `bin/`.
    #[cfg(unix)]
    fn link_sandbox(name: &str) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!("ss-link-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let app = root.join("app");
        std::fs::create_dir_all(&app).ok();
        std::fs::write(app.join("skillshare"), "").ok();
        (root.clone(), app, root.join("bin/skillshare"))
    }

    #[cfg(unix)]
    #[test]
    fn links_the_app_copy_into_a_new_bin_folder() {
        let (_root, app, link) = link_sandbox("new");
        let cli = app.join("skillshare");
        let linked = link_cli_at(&cli.to_string_lossy(), &link, &app).is_ok();
        assert_eq!((linked, links_to(&link, &cli)), (true, true));
    }

    #[cfg(unix)]
    #[test]
    fn never_replaces_a_real_cli_file() {
        let (_root, app, link) = link_sandbox("file");
        std::fs::create_dir_all(link.parent().unwrap_or(&app)).ok();
        std::fs::write(&link, "user binary").ok();
        let result = link_cli_at(&app.join("skillshare").to_string_lossy(), &link, &app);
        assert!(
            result.is_err() && std::fs::read_to_string(&link).is_ok_and(|s| s == "user binary")
        );
    }

    #[cfg(unix)]
    #[test]
    fn replaces_a_dangling_link() {
        let (root, app, link) = link_sandbox("dangling");
        std::fs::create_dir_all(link.parent().unwrap_or(&app)).ok();
        std::os::unix::fs::symlink(root.join("gone"), &link).ok();
        let cli = app.join("skillshare");
        let linked = link_cli_at(&cli.to_string_lossy(), &link, &app).is_ok();
        assert_eq!((linked, links_to(&link, &cli)), (true, true));
    }

    #[test]
    fn app_downloaded_cli_is_not_labelled_system_path() {
        let bin = std::path::Path::new("/data/com.skillshare.app/bin");
        assert_eq!(
            infer_source("/data/com.skillshare.app/bin/skillshare", bin),
            "github-release"
        );
    }

    #[test]
    fn homebrew_cellar_path_is_homebrew() {
        let bin = std::path::Path::new("/data/app/bin");
        assert_eq!(
            infer_source("/usr/local/Cellar/skillshare/0.23.0/bin/skillshare", bin),
            "homebrew"
        );
    }

    #[test]
    fn powershell_install_dir_is_recognised() {
        let bin = std::path::Path::new("/data/app/bin");
        let path = r"C:\Users\me\AppData\Local\Programs\skillshare\skillshare.exe";
        assert_eq!(infer_source(path, bin), "powershell-installer");
    }

    #[test]
    fn other_locations_stay_system_path() {
        let bin = std::path::Path::new("/data/app/bin");
        assert_eq!(
            infer_source("/home/me/.local/bin/skillshare", bin),
            "system-path"
        );
    }

    #[test]
    fn rejects_unknown_install_method() {
        assert!(install_invocation("npm").is_err());
    }

    #[test]
    fn brew_and_script_are_unix_only_and_powershell_is_windows_only() {
        assert_eq!(
            install_invocation("brew").is_ok(),
            !cfg!(target_os = "windows")
        );
        assert_eq!(
            install_invocation("script").is_ok(),
            !cfg!(target_os = "windows")
        );
        assert_eq!(
            install_invocation("powershell").is_ok(),
            cfg!(target_os = "windows")
        );
    }

    #[test]
    fn script_installs_to_user_bin_without_sudo() {
        if let Ok((_, args)) = install_invocation("script") {
            assert!(args[1].contains("INSTALL_DIR=\"$HOME/.local/bin\""));
        }
    }
}
