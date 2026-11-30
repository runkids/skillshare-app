use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tauri::Emitter;
use tokio::process::Child;
use tokio::sync::Mutex;

const DEFAULT_PORT: u16 = 19420;
const HEALTH_POLL_INTERVAL_MS: u64 = 500;
// 60s: the first start after a CLI version change downloads the Web UI assets first.
const HEALTH_POLL_MAX_RETRIES: u32 = 120;

/// Emitted with the new port after the server exited on its own and was restarted.
pub const SERVER_RESTARTED_EVENT: &str = "server-restarted";
/// Emitted when the server keeps exiting and supervision gives up.
pub const SERVER_STOPPED_EVENT: &str = "server-stopped";

/// How often the supervisor checks whether the server process is still alive.
const EXIT_POLL_INTERVAL: Duration = Duration::from_secs(1);
/// Wait before each restart; once exits outrun this list, supervision gives up.
const RESTART_DELAYS: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(5),
];
/// Exits older than this no longer count toward giving up.
const RESTART_WINDOW: Duration = Duration::from_secs(60);
/// How long a clean exit waits for the CLI's restart helper to bring up its server.
const SELF_RESTART_POLLS: u32 = 10;
const SELF_RESTART_POLL_INTERVAL: Duration = Duration::from_millis(500);

/// How long to wait before restarting, given when the server exited unexpectedly
/// (including the exit just seen), or `None` to stop restarting.
fn next_restart_delay(exits: &[Instant], now: Instant) -> Option<Duration> {
    let recent = exits
        .iter()
        .filter(|t| now.saturating_duration_since(**t) < RESTART_WINDOW)
        .count();
    RESTART_DELAYS.get(recent.saturating_sub(1)).copied()
}

/// The server this app spawned, as recorded in the pidfile.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ServerPid {
    pid: u32,
    port: u16,
}

fn pidfile_path() -> std::path::PathBuf {
    crate::utils::paths::app_data_dir().join("server.pid")
}

fn format_pidfile(server: ServerPid) -> String {
    format!("{} {}", server.pid, server.port)
}

fn parse_pidfile(contents: &str) -> Option<ServerPid> {
    let (pid, port) = contents.trim().split_once(' ')?;
    Some(ServerPid {
        pid: pid.parse().ok()?,
        port: port.parse().ok()?,
    })
}

/// Whether the recorded server is still running and still ours to kill: `lsof_pids`
/// (the `skillshare` processes listening on the recorded port) must include its pid.
/// A pid that died and was reused by anything else fails this check.
fn is_own_orphan(recorded: ServerPid, own_pid: u32, lsof_pids: &str) -> bool {
    recorded.pid != own_pid
        && lsof_pids
            .lines()
            .any(|line| line.trim().parse::<u32>() == Ok(recorded.pid))
}

/// Pids of `skillshare` processes listening on `port`, one per line; empty where `lsof`
/// is missing (Windows). lsof ORs its filters unless -a is given. `-c /^skillshare$/` is
/// an exact match so `skillshare-app` (the Tauri binary) never qualifies.
async fn skillshare_listeners(port: u16) -> String {
    crate::utils::process::command("lsof")
        .envs(crate::utils::env::build_env_for_child())
        .args([
            "-t",
            "-a",
            &format!("-iTCP:{port}"),
            "-sTCP:LISTEN",
            "-c",
            "/^skillshare$/",
        ])
        .output()
        .await
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// The Web UI's "Update now" makes the CLI restart itself: our server exits cleanly and
/// a helper it spawned starts a new server on the same port. That server is not ours to
/// supervise, and leaving it would push our relaunch to the next port and leave it
/// running after the app quits. Stop it, so the relaunch takes the port back.
///
/// `generation` moving past `ours` means a newer `start()` (the upgrade restart) owns the
/// port, so the listener is our own new server, not the CLI's: leave it alone.
async fn stop_self_restarted_server(port: u16, generation: &AtomicU64, ours: u64) {
    for _ in 0..SELF_RESTART_POLLS {
        let pids = skillshare_listeners(port).await;
        if generation.load(Ordering::SeqCst) != ours {
            return;
        }
        let pids: Vec<&str> = pids
            .lines()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        if !pids.is_empty() {
            log::info!(
                "Stopping the server the CLI restarted on port {port} (pid {})",
                pids.join(", ")
            );
            for pid in pids {
                let _ = crate::utils::process::command("kill")
                    .envs(crate::utils::env::build_env_for_child())
                    .args(["-TERM", pid])
                    .output()
                    .await;
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
            return;
        }
        tokio::time::sleep(SELF_RESTART_POLL_INTERVAL).await;
    }
}

/// Kill the server a previous app instance left running (crash, SIGKILL, dev restart).
/// Only the pid from our pidfile is a candidate, so a `skillshare ui` the user
/// started in a terminal is never touched.
async fn kill_orphaned_server() {
    let path = pidfile_path();
    let Ok(contents) = std::fs::read_to_string(&path) else {
        return;
    };
    let _ = std::fs::remove_file(&path);
    let Some(recorded) = parse_pidfile(&contents) else {
        return;
    };

    let lsof_pids = skillshare_listeners(recorded.port).await;
    if !is_own_orphan(recorded, std::process::id(), &lsof_pids) {
        return;
    }
    log::info!(
        "Killing orphaned skillshare server (pid={}) on port {}",
        recorded.pid,
        recorded.port
    );
    let _ = crate::utils::process::command("kill")
        .envs(crate::utils::env::build_env_for_child())
        .args(["-TERM", &recorded.pid.to_string()])
        .output()
        .await;
    // Give it a moment to exit
    tokio::time::sleep(Duration::from_millis(300)).await;
}

/// What `start()` was asked to run, kept so the supervisor can relaunch it.
#[derive(Clone)]
struct Launch {
    cli_path: String,
    project_dir: Option<String>,
    is_project_mode: bool,
}

/// A launch and its CLI binary's mtime at that moment.
type LaunchedBinary = (Launch, Option<u64>);

#[derive(Clone)]
pub struct ServerManager {
    process: Arc<Mutex<Option<Child>>>,
    port: Arc<Mutex<u16>>,
    /// Bumped by every `stop()` (and so every `start()`); a supervisor only acts
    /// while the generation it was started with is still current.
    generation: Arc<AtomicU64>,
    /// When the server exited unexpectedly, for the restart backoff.
    exits: Arc<Mutex<Vec<Instant>>>,
    /// Held across start, stop and each supervised restart, so `stop()` waits for a
    /// restart in progress and then kills it instead of missing the new process.
    lifecycle: Arc<Mutex<()>>,
    /// The last launch and its CLI binary's mtime, to spot an upgrade made outside the app.
    launched: Arc<Mutex<Option<LaunchedBinary>>>,
    app: Arc<OnceLock<tauri::AppHandle>>,
}

impl ServerManager {
    pub fn new() -> Self {
        Self {
            process: Arc::new(Mutex::new(None)),
            port: Arc::new(Mutex::new(DEFAULT_PORT)),
            generation: Arc::new(AtomicU64::new(0)),
            exits: Arc::new(Mutex::new(Vec::new())),
            lifecycle: Arc::new(Mutex::new(())),
            launched: Arc::new(Mutex::new(None)),
            app: Arc::new(OnceLock::new()),
        }
    }

    /// Give the manager a handle for emitting server events to the web view.
    pub fn set_app_handle(&self, app: tauri::AppHandle) {
        let _ = self.app.set(app);
    }

    pub async fn get_port(&self) -> u16 {
        *self.port.lock().await
    }

    /// Start the skillshare UI server and restart it if it exits on its own.
    /// Stops any existing process first. Tries the preferred port (default 19420) and the
    /// next 10 ports until one is free.
    ///
    /// The server is launched via `current_dir()`:
    /// - Project mode: `cd {project_dir} && skillshare ui -p --port N --no-open`
    /// - Global mode:  `cd ~ && skillshare ui --port N --no-open`
    pub async fn start(
        &self,
        cli_path: &str,
        project_dir: Option<&str>,
        is_project_mode: bool,
    ) -> Result<u16, String> {
        let launch = Launch {
            cli_path: cli_path.to_string(),
            project_dir: project_dir.map(str::to_string),
            is_project_mode,
        };
        let _lifecycle = self.lifecycle.lock().await;
        self.end_generation().await;
        let generation = self.generation.load(Ordering::SeqCst);
        self.exits.lock().await.clear();
        let port = self.launch(&launch).await?;
        let this = self.clone();
        tauri::async_runtime::spawn(async move { this.supervise(launch, generation).await });
        Ok(port)
    }

    /// Replace the server process and wait until it answers. Returns its port.
    async fn launch(&self, launch: &Launch) -> Result<u16, String> {
        let Launch {
            cli_path,
            project_dir,
            is_project_mode,
        } = launch;
        let (project_dir, is_project_mode) = (project_dir.as_deref(), *is_project_mode);
        self.kill_process().await;

        // Use preferred port from settings, try up to 10 ports from there
        let meta = crate::services::cli_manager::load_meta();
        let base_port = meta.preferred_port.unwrap_or(DEFAULT_PORT);
        let end_port = base_port + 10;

        // Kill the server a previous app instance left behind, if any
        kill_orphaned_server().await;

        let mut chosen_port = None;

        for port in base_port..=end_port {
            if !is_port_in_use(port).await {
                chosen_port = Some(port);
                break;
            }
        }

        let chosen_port = chosen_port.ok_or_else(|| {
            format!(
                "All ports {base_port}-{end_port} are in use. \
                 Try changing the port in Settings or kill existing processes."
            )
        })?;

        let mut cmd = crate::utils::process::command(cli_path);

        if is_project_mode {
            cmd.args(["ui", "-p", "--port", &chosen_port.to_string(), "--no-open"]);
        } else {
            cmd.args(["ui", "--port", &chosen_port.to_string(), "--no-open"]);
        }

        if let Some(dir) = project_dir {
            let resolved = if dir.starts_with('~') {
                let home = dirs::home_dir()
                    .ok_or_else(|| "Unable to resolve home directory".to_string())?;
                dir.replacen('~', &home.to_string_lossy(), 1)
            } else {
                dir.to_string()
            };
            cmd.current_dir(&resolved);
        }

        // Finder-launched apps get a minimal PATH; the Web UI shells out to git, brew, editors,
        // and finds agent CLIs (claude, codex, ...) on it.
        crate::utils::env::load_login_shell_path().await;
        cmd.envs(crate::utils::env::build_env_for_child());
        cmd.stdin(std::process::Stdio::null());
        // Keep the server's output so a failed start can say why. Truncated on every start.
        let log_path = server_log_path();
        match std::fs::File::create(&log_path).and_then(|f| Ok((f.try_clone()?, f))) {
            Ok((out, err)) => {
                cmd.stdout(out);
                cmd.stderr(err);
            }
            Err(e) => {
                log::warn!("Cannot write {}: {e}", log_path.display());
                cmd.stdout(std::process::Stdio::null());
                cmd.stderr(std::process::Stdio::null());
            }
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("Failed to spawn server: {e}"))?;
        crate::utils::process::end_with_app(&child);
        *self.launched.lock().await = Some((
            launch.clone(),
            crate::services::cli_manager::binary_modified_ms(cli_path),
        ));

        if let Some(pid) = child.id() {
            let record = format_pidfile(ServerPid {
                pid,
                port: chosen_port,
            });
            if let Err(e) = std::fs::write(pidfile_path(), record) {
                log::warn!("Cannot write server pidfile: {e}");
            }
        }

        // Port before process: once the process is recorded, `is_running` checks this port.
        {
            let mut p = self.port.lock().await;
            *p = chosen_port;
        }
        {
            let mut proc = self.process.lock().await;
            *proc = Some(child);
        }

        // Wait for the server to become ready
        self.wait_for_ready(chosen_port).await?;

        Ok(chosen_port)
    }

    /// Restart the server when its CLI binary changed since launch, as after `skillshare
    /// upgrade` in a terminal. The upgrade deletes the old version's Web UI files, which the
    /// running server keeps serving from, so its pages break until it restarts.
    pub async fn restart_if_upgraded(&self) {
        let Some((launch, modified)) = self.launched.lock().await.clone() else {
            return;
        };
        if self.process.lock().await.is_none() || !binary_changed(&launch.cli_path, modified) {
            return;
        }
        log::info!("CLI binary changed; restarting the skillshare server on it");
        let Launch {
            cli_path,
            project_dir,
            is_project_mode,
        } = launch;
        match self
            .start(&cli_path, project_dir.as_deref(), is_project_mode)
            .await
        {
            Ok(port) => self.emit(SERVER_RESTARTED_EVENT, port),
            Err(e) => log::warn!("Failed to restart skillshare server after a CLI upgrade: {e}"),
        }
    }

    /// Kill the running server process if any and end its supervision.
    pub async fn stop(&self) -> Result<(), String> {
        let _lifecycle = self.lifecycle.lock().await;
        self.end_generation().await;
        Ok(())
    }

    /// End the current supervision and kill its process. Callers hold `lifecycle`.
    async fn end_generation(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.kill_process().await;
    }

    async fn kill_process(&self) {
        let mut proc = self.process.lock().await;
        if let Some(ref mut child) = *proc {
            child.kill().await.ok();
            child.wait().await.ok();
            let _ = std::fs::remove_file(pidfile_path());
        }
        *proc = None;
    }

    /// Restart the server with backoff whenever it exits without `stop()`, until it
    /// keeps exiting (see `next_restart_delay`) or the generation moves on.
    async fn supervise(self, launch: Launch, generation: u64) {
        while let Some(status) = self.wait_for_exit(generation).await {
            log::warn!("skillshare server exited unexpectedly ({status})");
            if status.success() {
                stop_self_restarted_server(self.get_port().await, &self.generation, generation)
                    .await;
            }
            loop {
                let delay = {
                    let mut exits = self.exits.lock().await;
                    let now = Instant::now();
                    exits.push(now);
                    exits.retain(|t| now.saturating_duration_since(*t) < RESTART_WINDOW);
                    next_restart_delay(&exits, now)
                };
                let Some(delay) = delay else {
                    log::error!("skillshare server keeps exiting; not restarting it again");
                    self.emit(SERVER_STOPPED_EVENT, ());
                    return;
                };
                tokio::time::sleep(delay).await;
                let _lifecycle = self.lifecycle.lock().await;
                if self.generation.load(Ordering::SeqCst) != generation {
                    return;
                }
                match self.launch(&launch).await {
                    Ok(port) => {
                        log::info!("Restarted skillshare server on port {port}");
                        self.emit(SERVER_RESTARTED_EVENT, port);
                        break;
                    }
                    Err(e) => log::warn!("Failed to restart skillshare server: {e}"),
                }
            }
        }
    }

    /// Wait until the server process exits. `None` once `stop()` has ended this generation.
    async fn wait_for_exit(&self, generation: u64) -> Option<std::process::ExitStatus> {
        loop {
            tokio::time::sleep(EXIT_POLL_INTERVAL).await;
            let mut proc = self.process.lock().await;
            if self.generation.load(Ordering::SeqCst) != generation {
                return None;
            }
            if let Some(status) = proc.as_mut()?.try_wait().ok().flatten() {
                return Some(status);
            }
        }
    }

    fn emit<S: serde::Serialize + Clone>(&self, event: &str, payload: S) {
        if let Some(app) = self.app.get() {
            if let Err(e) = app.emit(event, payload) {
                log::warn!("Failed to emit {event}: {e}");
            }
        }
    }

    /// Check if the server this app started is responding on its port. Another server on
    /// that port, such as one an earlier app instance left behind, does not count: it may
    /// serve an older Web UI whose files are gone, which renders a blank page.
    pub async fn is_running(&self) -> bool {
        if self.process.lock().await.is_none() {
            return false;
        }
        let port = self.get_port().await;
        health_check(port).await
    }

    /// Poll the server health endpoint until ready, the process exits, or timeout (60s).
    async fn wait_for_ready(&self, port: u16) -> Result<(), String> {
        for _ in 0..HEALTH_POLL_MAX_RETRIES {
            if health_check(port).await {
                return Ok(());
            }
            let exited = match self.process.lock().await.as_mut() {
                Some(child) => child.try_wait().ok().flatten(),
                None => None,
            };
            if let Some(status) = exited {
                return Err(with_server_output(format!(
                    "Server exited early ({status})"
                )));
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(HEALTH_POLL_INTERVAL_MS)).await;
        }
        Err(with_server_output(format!(
            "Server on port {port} did not become ready within {}s",
            (HEALTH_POLL_INTERVAL_MS * HEALTH_POLL_MAX_RETRIES as u64) / 1000
        )))
    }
}

/// Whether the binary at `cli_path` no longer has the mtime it had at launch.
fn binary_changed(cli_path: &str, launched_ms: Option<u64>) -> bool {
    crate::services::cli_manager::binary_modified_ms(cli_path) != launched_ms
}

const SERVER_LOG_TAIL_LINES: usize = 20;

fn server_log_path() -> std::path::PathBuf {
    crate::utils::paths::logs_dir().join("server.log")
}

/// Append the end of the server's output to a start failure, when there is any.
fn with_server_output(message: String) -> String {
    let output = std::fs::read_to_string(server_log_path()).unwrap_or_default();
    let output = crate::services::cli_manager::strip_ansi(&output);
    match tail(output.trim_start(), SERVER_LOG_TAIL_LINES) {
        "" => message,
        tail => format!("{message}\n\nServer output:\n{tail}"),
    }
}

pub(crate) fn tail(text: &str, lines: usize) -> &str {
    let text = text.trim_end();
    let start = text
        .rmatch_indices('\n')
        .nth(lines.saturating_sub(1))
        .map_or(0, |(i, _)| i + 1);
    &text[start..]
}

/// Check if the server health endpoint responds on the given port.
///
/// `/api/health` only reports that the server answers. `/api/overview` walks every skill
/// and checks the repositories, so it can time out on a server that is alive (issue #155).
///
/// The request never goes through a proxy: a system or environment proxy cannot
/// reach this machine's loopback server, so the probe would time out (issue #141).
pub async fn health_check(port: u16) -> bool {
    let url = format!("http://localhost:{port}/api/health");
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_secs(2))
        .build();

    let Ok(client) = client else {
        return false;
    };

    matches!(client.get(&url).send().await, Ok(resp) if resp.status().is_success())
}

/// Quick check if a port is in use: anything accepting a TCP connection counts.
async fn is_port_in_use(port: u16) -> bool {
    // Try a TCP connect to see if something is listening
    tokio::net::TcpStream::connect(format!("127.0.0.1:{port}"))
        .await
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exits_ago(now: Instant, secs: &[u64]) -> Vec<Instant> {
        secs.iter().map(|s| now - Duration::from_secs(*s)).collect()
    }

    #[test]
    fn restart_delays_back_off_with_each_recent_exit() {
        let now = Instant::now();
        let delays: Vec<_> = [vec![0], vec![5, 0], vec![10, 5, 0]]
            .iter()
            .map(|ago| next_restart_delay(&exits_ago(now, ago), now))
            .collect();
        assert_eq!(
            delays,
            [
                Some(Duration::from_secs(1)),
                Some(Duration::from_secs(2)),
                Some(Duration::from_secs(5))
            ]
        );
    }

    #[test]
    fn restarting_gives_up_after_too_many_exits_within_a_minute() {
        let now = Instant::now();
        assert_eq!(
            next_restart_delay(&exits_ago(now, &[30, 20, 10, 0]), now),
            None
        );
    }

    #[test]
    fn exits_older_than_a_minute_do_not_count() {
        let now = Instant::now();
        assert_eq!(
            next_restart_delay(&exits_ago(now, &[300, 200, 100, 0]), now),
            Some(Duration::from_secs(1))
        );
    }

    #[test]
    fn pidfile_round_trips() {
        let server = ServerPid {
            pid: 4242,
            port: 19421,
        };
        assert_eq!(parse_pidfile(&format_pidfile(server)), Some(server));
    }

    #[test]
    fn malformed_pidfile_is_ignored() {
        assert_eq!(parse_pidfile("not a pid"), None);
    }

    const RECORDED: ServerPid = ServerPid {
        pid: 4242,
        port: 19420,
    };

    #[test]
    fn recorded_server_still_listening_is_killed() {
        assert!(is_own_orphan(RECORDED, 1, "4242\n"));
    }

    #[test]
    fn other_skillshare_on_the_port_is_left_alone() {
        // A `skillshare ui` the user started themselves: not the pid we recorded.
        assert!(!is_own_orphan(RECORDED, 1, "5151\n"));
    }

    #[test]
    fn recorded_server_no_longer_listening_is_left_alone() {
        assert!(!is_own_orphan(RECORDED, 1, ""));
    }

    /// Serve `200 OK` to every request on a free loopback port.
    fn stand_in_server() -> std::io::Result<u16> {
        serve(|_| true)
    }

    /// Serve `200 OK` to requests whose first line `ok` accepts, `404` to the rest.
    fn serve(ok: fn(&str) -> bool) -> std::io::Result<u16> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        std::thread::spawn(move || {
            use std::io::{Read, Write};
            for mut stream in listener.incoming().flatten() {
                let mut buf = [0; 1024];
                let n = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]);
                let reply: &[u8] = if ok(request.lines().next().unwrap_or("")) {
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}"
                } else {
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n"
                };
                let _ = stream.write_all(reply);
            }
        });
        Ok(port)
    }

    #[tokio::test]
    async fn health_check_asks_the_health_endpoint() -> std::io::Result<()> {
        // The overview walks every skill and can time out on a live server (issue #155).
        let port = serve(|line| line.starts_with("GET /api/health "))?;

        assert!(health_check(port).await);
        Ok(())
    }

    #[tokio::test]
    async fn health_check_ignores_a_configured_proxy() -> std::io::Result<()> {
        let port = stand_in_server()?;
        // A proxy that refuses connections: a probe routed through it fails (issue #141).
        let closed = std::net::TcpListener::bind("127.0.0.1:0")?
            .local_addr()?
            .port();
        std::env::set_var("HTTP_PROXY", format!("http://127.0.0.1:{closed}"));

        let healthy = health_check(port).await;
        std::env::remove_var("HTTP_PROXY");

        assert!(healthy);
        Ok(())
    }

    #[tokio::test]
    async fn a_server_the_app_did_not_start_is_not_running() -> std::io::Result<()> {
        let port = stand_in_server()?;
        let server = ServerManager::new();
        *server.port.lock().await = port;
        assert!(
            health_check(port).await,
            "the stand-in server should answer"
        );

        assert!(!server.is_running().await);
        Ok(())
    }

    #[test]
    fn a_replaced_binary_counts_as_changed() -> std::io::Result<()> {
        let path = std::env::temp_dir().join(format!("skillshare-bin-{}", std::process::id()));
        let file = std::fs::File::create(&path)?;
        let cli_path = path.to_string_lossy().into_owned();
        let launched = crate::services::cli_manager::binary_modified_ms(&cli_path);
        let unchanged = binary_changed(&cli_path, launched);

        file.set_modified(std::time::SystemTime::now() + Duration::from_secs(60))?;
        let changed = binary_changed(&cli_path, launched);
        std::fs::remove_file(&path)?;

        assert_eq!((unchanged, changed), (false, true));
        Ok(())
    }

    #[test]
    fn own_pid_is_never_killed() {
        assert!(!is_own_orphan(RECORDED, 4242, "4242\n"));
    }

    #[test]
    fn tail_keeps_the_last_lines() {
        assert_eq!(tail("a\nb\nc\n", 2), "b\nc");
    }

    #[test]
    fn tail_returns_everything_when_short() {
        assert_eq!(tail("only line\n", 20), "only line");
    }
}
