use std::ffi::OsStr;

/// A child process that opens no console window on Windows.
///
/// The release app is a GUI-subsystem binary with no console of its own, so Windows
/// gives every console program it starts (the CLI, git, `where`) a new visible window.
/// Every spawn goes through here; children of a hidden-console process share it.
/// Nobody can answer a git credential prompt on a hidden console, so git fails at
/// once instead of waiting forever, as it does on macOS and Linux without a tty.
pub fn command(program: impl AsRef<OsStr>) -> tokio::process::Command {
    #[allow(unused_mut)]
    let mut cmd = tokio::process::Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .env("GIT_TERMINAL_PROMPT", "0");
    cmd
}

/// End `child` when this app process ends, even when it crashes or is killed, so the server
/// it started does not keep its port. A normal quit stops the server before this matters.
pub fn end_with_app(child: &tokio::process::Child) {
    #[cfg(unix)]
    if let Some(pid) = child.id() {
        if let Err(e) = kill_when_app_ends(std::process::id(), pid) {
            log::warn!("{UNTIED}: {e}");
        }
    }
    #[cfg(windows)]
    job::assign(child);
}

const UNTIED: &str = "Cannot tie the server to the app's lifetime";

/// Start a shell that, while `child_pid` lives, checks `app_pid` every 2 s and sends the
/// child SIGTERM once the app is gone. macOS has no parent-death signal, so a separate
/// process has to watch.
#[cfg(unix)]
fn kill_when_app_ends(app_pid: u32, child_pid: u32) -> std::io::Result<tokio::process::Child> {
    const WATCH: &str = "while kill -0 \"$2\" 2>/dev/null; do \
         kill -0 \"$1\" 2>/dev/null || { kill -TERM \"$2\"; break; }; sleep 2; done";
    command("/bin/sh")
        .args([
            "-c",
            WATCH,
            "sh",
            &app_pid.to_string(),
            &child_pid.to_string(),
        ])
        .envs(crate::utils::env::build_env_for_child())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
}

/// A job that kills its processes when its last handle closes, which happens when this app
/// process ends in any way. The handle is never closed by hand.
///
/// Only the server is meant to be tied to the app, as on Unix, so the job lets processes
/// leave it. The CLI (0.24+) sees `BREAKAWAY_OK` and binds itself to a nested job of its own:
/// its foreground children (git) then stop with it, while the editor, browser and restart
/// helper it starts with `CREATE_BREAKAWAY_FROM_JOB` leave both jobs. Without that, every
/// editor opened from the dashboard would close when the app quits. `SILENT_BREAKAWAY_OK`
/// keeps every child of an older CLI out of the job, as before.
#[cfg(windows)]
mod job {
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_BREAKAWAY_OK, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK,
    };

    struct Job(HANDLE);
    // A job handle can be used from any thread.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    fn kill_on_close_job() -> Option<HANDLE> {
        static JOB: OnceLock<Option<Job>> = OnceLock::new();
        JOB.get_or_init(|| unsafe {
            let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if job.is_null() {
                return None;
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                | JOB_OBJECT_LIMIT_BREAKAWAY_OK
                | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
            let set = SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                std::ptr::from_ref(&info).cast(),
                std::mem::size_of_val(&info) as u32,
            );
            (set != 0).then_some(Job(job))
        })
        .as_ref()
        .map(|job| job.0)
    }

    pub fn assign(child: &tokio::process::Child) {
        let (Some(job), Some(process)) = (kill_on_close_job(), child.raw_handle()) else {
            log::warn!("{}: no job object", super::UNTIED);
            return;
        };
        if unsafe { AssignProcessToJobObject(job, process) } == 0 {
            log::warn!("{}: {}", super::UNTIED, std::io::Error::last_os_error());
        }
    }
}

#[cfg(test)]
mod tests {
    /// A spawn that bypasses `command` brings back the console windows of issue #106.
    #[test]
    fn app_code_spawns_only_through_command() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut stack = vec![src];
        let mut offenders = Vec::new();
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("read {dir:?}: {e}")) {
                let path = entry
                    .unwrap_or_else(|e| panic!("entry in {dir:?}: {e}"))
                    .path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.ends_with("utils/process.rs") || path.extension() != Some("rs".as_ref()) {
                    continue;
                }
                let text =
                    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
                // Test modules spawn themselves with std::process; only app code is checked.
                let app_code = text
                    .split("#[cfg(test)]\nmod tests")
                    .next()
                    .unwrap_or_default();
                if app_code.contains("Command::new(") {
                    offenders.push(path.display().to_string());
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "use utils::process::command in {offenders:?}"
        );
    }

    /// The server must not outlive an app that crashed or was killed (it would keep its port).
    #[cfg(unix)]
    #[tokio::test]
    async fn a_watched_child_ends_when_the_app_ends() -> std::io::Result<()> {
        let mut app = std::process::Command::new("sleep").arg("30").spawn()?;
        let mut child = std::process::Command::new("sleep").arg("30").spawn()?;
        let _watch = super::kill_when_app_ends(app.id(), child.id())?;

        app.kill()?;
        app.wait()?;
        let mut ended = None;
        for _ in 0..50 {
            ended = child.try_wait()?;
            if ended.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = child.kill();

        assert!(ended.is_some(), "the child outlived the app");
        Ok(())
    }
}
