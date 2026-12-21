//! User-level background service management (systemd --user on Linux, launchd on macOS).

use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;

use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::{
    default_home, load_persisted_server_config, DaemonAction, DEFAULT_HOST, DEFAULT_PORT,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DaemonStatus {
    pub supported: bool,
    pub manager: String,
    pub unit_name: String,
    pub unit_path: Option<String>,
    pub installed: bool,
    pub active: bool,
    pub enabled: bool,
    pub running_under_daemon: bool,
    pub detail: String,
}

fn run_checked(program: &str, args: &[&str]) -> Result<()> {
    let output = ProcessCommand::new(program)
        .args(args)
        .output()
        .with_context(|| format!("failed to run {program}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        if detail.is_empty() {
            bail!("{program} {} failed with {}", args.join(" "), output.status);
        }
        bail!("{program} {} failed: {detail}", args.join(" "));
    }
    Ok(())
}

fn run_quiet(program: &str, args: &[&str]) -> Result<bool> {
    let status = ProcessCommand::new(program)
        .args(args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .with_context(|| format!("failed to run {program}"))?;
    Ok(status.success())
}

fn resolve_install_endpoint(
    host: Option<String>,
    port: Option<u16>,
    wasmline_home: Option<PathBuf>,
) -> (String, u16, PathBuf) {
    let home = wasmline_home.unwrap_or_else(default_home);
    let data_dir = home.join("ui");
    let saved = load_persisted_server_config(&data_dir);
    let resolved_host = host
        .or_else(|| saved.as_ref().map(|item| item.host.clone()))
        .unwrap_or_else(|| DEFAULT_HOST.to_string());
    let resolved_port = port
        .or_else(|| saved.as_ref().map(|item| item.port))
        .unwrap_or(DEFAULT_PORT);
    (resolved_host, resolved_port, home)
}

#[cfg(target_os = "linux")]
const LINUX_UNIT: &str = "wasmline-ui.service";

#[cfg(target_os = "linux")]
fn service_unit_path() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| anyhow!("HOME is not set"))?;
    Ok(PathBuf::from(home).join(".config/systemd/user/wasmline-ui.service"))
}

#[cfg(target_os = "linux")]
fn write_linux_unit(host: &str, port: u16, wasmline_home: &Path, exe_override: Option<&Path>) -> Result<PathBuf> {
    let exe = match exe_override {
        Some(path) => path.canonicalize().unwrap_or_else(|_| path.to_path_buf()),
        None => std::env::current_exe()?.canonicalize()?,
    };
    let unit_path = service_unit_path()?;
    if let Some(parent) = unit_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let unit = format!(
        "[Unit]\nDescription=wasmline-ui\nAfter=network.target\n\n[Service]\nExecStart={} serve --host {} --port {}\nRestart=on-failure\nEnvironment=WASMLINE_HOME={}\n\n[Install]\nWantedBy=default.target\n",
        exe.display(),
        host,
        port,
        wasmline_home.display()
    );
    std::fs::write(&unit_path, unit)?;
    Ok(unit_path)
}

#[cfg(target_os = "linux")]
pub(crate) fn inspect_status() -> DaemonStatus {
    let unit_path = service_unit_path().ok();
    let installed = unit_path.as_ref().map(|p| p.is_file()).unwrap_or(false);
    let active = run_quiet("systemctl", &["--user", "is-active", "--quiet", LINUX_UNIT]).unwrap_or(false);
    let enabled = run_quiet("systemctl", &["--user", "is-enabled", "--quiet", LINUX_UNIT]).unwrap_or(false);

    let main_pid = ProcessCommand::new("systemctl")
        .args(["--user", "show", "-p", "MainPID", "--value", LINUX_UNIT])
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let running_under_daemon = active
        && (main_pid == std::process::id() || std::env::var_os("INVOCATION_ID").is_some());

    let detail = if active {
        if enabled {
            "systemd --user service is active and enabled at login".into()
        } else {
            "systemd --user service is active (autostart disabled)".into()
        }
    } else if installed {
        "systemd --user unit is installed but currently stopped".into()
    } else {
        "systemd --user service is not installed".into()
    };

    DaemonStatus {
        supported: true,
        manager: "systemd".into(),
        unit_name: LINUX_UNIT.into(),
        unit_path: unit_path.map(|p| p.display().to_string()),
        installed,
        active,
        enabled,
        running_under_daemon,
        detail,
    }
}

fn rewrite_linux_unit_exec_start(unit_contents: &str, new_exe: &Path) -> Option<String> {
    let new_exe_str = new_exe.to_string_lossy();
    let mut changed = false;
    let mut lines = Vec::new();
    for line in unit_contents.lines() {
        if let Some(rest) = line.strip_prefix("ExecStart=") {
            let trimmed = rest.trim_start();
            let args = match trimmed.find(char::is_whitespace) {
                Some(idx) => &trimmed[idx..],
                None => "",
            };
            let updated = format!("ExecStart={new_exe_str}{args}");
            if updated != line {
                changed = true;
            }
            lines.push(updated);
        } else {
            lines.push(line.to_string());
        }
    }
    if !changed {
        return None;
    }
    let mut out = lines.join("\n");
    if unit_contents.ends_with('\n') {
        out.push('\n');
    }
    Some(out)
}

#[cfg(target_os = "linux")]
pub(crate) fn update_unit_executable_if_installed(new_exe: &Path) -> Result<bool> {
    if cfg!(test) {
        return Ok(false);
    }
    let unit_path = service_unit_path()?;
    if !unit_path.is_file() {
        return Ok(false);
    }
    let canonical = new_exe.canonicalize().unwrap_or_else(|_| new_exe.to_path_buf());
    let contents = std::fs::read_to_string(&unit_path)?;
    if let Some(updated) = rewrite_linux_unit_exec_start(&contents, &canonical) {
        std::fs::write(&unit_path, updated)?;
        run_checked("systemctl", &["--user", "daemon-reload"])?;
        return Ok(true);
    }
    Ok(false)
}

#[cfg(target_os = "linux")]
pub(crate) fn sync_unit_if_installed(host: &str, port: u16, wasmline_home: &Path) -> Result<bool> {
    sync_unit_if_installed_with_exe(host, port, wasmline_home, None)
}

#[cfg(target_os = "linux")]
pub(crate) fn sync_unit_if_installed_with_exe(
    host: &str,
    port: u16,
    wasmline_home: &Path,
    exe_override: Option<&Path>,
) -> Result<bool> {
    if cfg!(test) {
        return Ok(false);
    }
    let unit_path = service_unit_path()?;
    if !unit_path.is_file() {
        return Ok(false);
    }
    write_linux_unit(host, port, wasmline_home, exe_override)?;
    run_checked("systemctl", &["--user", "daemon-reload"])?;
    Ok(true)
}

#[cfg(target_os = "linux")]
pub(crate) fn install_service(host: &str, port: u16, wasmline_home: &Path, start_now: bool) -> Result<PathBuf> {
    if cfg!(test) {
        bail!("daemon install is disabled during unit tests");
    }
    let unit_path = write_linux_unit(host, port, wasmline_home, None)?;
    run_checked("systemctl", &["--user", "daemon-reload"])?;
    if start_now {
        run_checked("systemctl", &["--user", "enable", LINUX_UNIT])?;
        // Use restart (not just `enable --now`) so an already-running old binary/port
        // immediately reloads into the newly written ExecStart unit.
        run_checked("systemctl", &["--user", "restart", LINUX_UNIT])?;
    } else {
        run_checked("systemctl", &["--user", "enable", LINUX_UNIT])?;
    }
    Ok(unit_path)
}

#[cfg(target_os = "linux")]
pub(crate) fn set_autostart(enabled: bool) -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    if enabled {
        run_checked("systemctl", &["--user", "enable", LINUX_UNIT])
    } else {
        run_checked("systemctl", &["--user", "disable", LINUX_UNIT])
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn uninstall_service() -> Result<()> {
    uninstall_service_with_stop(true)
}

#[cfg(target_os = "linux")]
pub(crate) fn uninstall_service_keep_running() -> Result<()> {
    uninstall_service_with_stop(false)
}

#[cfg(target_os = "linux")]
fn uninstall_service_with_stop(stop_now: bool) -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    if stop_now {
        let _ = run_quiet("systemctl", &["--user", "disable", "--now", LINUX_UNIT]);
    } else {
        // Remove autostart & unit file WITHOUT killing the currently running wasmline-ui process.
        let _ = run_quiet("systemctl", &["--user", "disable", LINUX_UNIT]);
    }
    let path = service_unit_path()?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    let _ = run_checked("systemctl", &["--user", "daemon-reload"]);
    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) fn start_service() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    // Use --no-block so a conflicting/failing unit never hangs the HTTP request indefinitely.
    run_checked("systemctl", &["--user", "start", "--no-block", LINUX_UNIT])?;
    for _ in 0..12 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        if run_quiet("systemctl", &["--user", "is-active", "--quiet", LINUX_UNIT]).unwrap_or(false) {
            return Ok(());
        }
        let state = ProcessCommand::new("systemctl")
            .args(["--user", "show", "-p", "ActiveState", "--value", LINUX_UNIT])
            .output()
            .ok()
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if state == "failed" {
            let sub = ProcessCommand::new("systemctl")
                .args(["--user", "show", "-p", "Result", "--value", LINUX_UNIT])
                .output()
                .ok()
                .and_then(|out| String::from_utf8(out.stdout).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            bail!(
                "systemd user service failed to start ({}); check `journalctl --user -u {LINUX_UNIT} -n 20`",
                if sub.is_empty() { "failed" } else { &sub }
            );
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) fn stop_service() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    run_checked("systemctl", &["--user", "stop", "--no-block", LINUX_UNIT])
}

#[cfg(target_os = "linux")]
pub(crate) fn restart_service() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    run_checked("systemctl", &["--user", "restart", "--no-block", LINUX_UNIT])
}

#[cfg(target_os = "linux")]
pub(crate) fn daemon_action(action: DaemonAction) -> Result<()> {
    match action {
        DaemonAction::Install(options) => {
            let (host, port, home) = resolve_install_endpoint(options.host, options.port, options.wasmline_home);
            let unit_path = install_service(&host, port, &home, true)?;
            println!(
                "installed and started {LINUX_UNIT} ({}), logs: journalctl --user -u {LINUX_UNIT}",
                unit_path.display()
            );
        }
        DaemonAction::Uninstall => {
            uninstall_service()?;
            println!("removed {LINUX_UNIT}");
        }
        DaemonAction::Start => start_service()?,
        DaemonAction::Stop => stop_service()?,
        DaemonAction::Restart => restart_service()?,
        DaemonAction::Status => {
            let status = ProcessCommand::new("systemctl")
                .args(["--user", "status", "--no-pager", LINUX_UNIT])
                .status()?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "linux")]
pub(crate) fn restart_if_active() -> Result<bool> {
    let active = run_quiet("systemctl", &["--user", "is-active", "--quiet", LINUX_UNIT]).unwrap_or(false);
    if !active {
        return Ok(false);
    }
    restart_service()?;
    Ok(true)
}

#[cfg(target_os = "macos")]
const MACOS_LABEL: &str = "dev.wasmline.ui";

#[cfg(target_os = "macos")]
fn service_plist_path() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| anyhow!("HOME is not set"))?;
    Ok(PathBuf::from(home).join("Library/LaunchAgents/dev.wasmline.ui.plist"))
}

#[cfg(target_os = "macos")]
fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(target_os = "macos")]
fn macos_domains() -> Result<(String, String)> {
    let uid_output = ProcessCommand::new("id").arg("-u").output()?;
    let uid = String::from_utf8_lossy(&uid_output.stdout).trim().to_string();
    Ok((format!("gui/{uid}"), format!("gui/{uid}/{MACOS_LABEL}")))
}

#[cfg(target_os = "macos")]
fn write_macos_plist(host: &str, port: u16, wasmline_home: &Path, exe_override: Option<&Path>) -> Result<PathBuf> {
    let exe = match exe_override {
        Some(path) => path.canonicalize().unwrap_or_else(|_| path.to_path_buf()),
        None => std::env::current_exe()?.canonicalize()?,
    };
    let plist_path = service_plist_path()?;
    if let Some(parent) = plist_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let log_path = PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("Library/Logs/wasmline-ui.log");
    let plist = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n<key>Label</key><string>{MACOS_LABEL}</string>\n<key>ProgramArguments</key>\n<array>\n<string>{}</string>\n<string>serve</string>\n<string>--host</string>\n<string>{}</string>\n<string>--port</string>\n<string>{}</string>\n</array>\n<key>RunAtLoad</key><true/>\n<key>KeepAlive</key><true/>\n<key>EnvironmentVariables</key>\n<dict>\n<key>WASMLINE_HOME</key><string>{}</string>\n</dict>\n<key>StandardOutPath</key><string>{}</string>\n<key>StandardErrorPath</key><string>{}</string>\n</dict>\n</plist>\n",
        xml_escape(&exe.to_string_lossy()),
        xml_escape(host),
        port,
        xml_escape(&wasmline_home.to_string_lossy()),
        xml_escape(&log_path.to_string_lossy()),
        xml_escape(&log_path.to_string_lossy()),
    );
    std::fs::write(&plist_path, plist)?;
    Ok(plist_path)
}

#[cfg(target_os = "macos")]
pub(crate) fn inspect_status() -> DaemonStatus {
    let plist_path = service_plist_path().ok();
    let installed = plist_path.as_ref().map(|p| p.is_file()).unwrap_or(false);
    let active = macos_domains()
        .ok()
        .and_then(|(_, target)| run_quiet("launchctl", &["print", &target]).ok())
        .unwrap_or(false);
    let running_under_daemon = active
        && std::env::var("XPC_SERVICE_NAME")
            .map(|name| name.contains(MACOS_LABEL))
            .unwrap_or(false);
    let detail = if active {
        "launchd user agent is loaded and running".into()
    } else if installed {
        "launchd plist is installed but not loaded".into()
    } else {
        "launchd user agent is not installed".into()
    };
    DaemonStatus {
        supported: true,
        manager: "launchd".into(),
        unit_name: MACOS_LABEL.into(),
        unit_path: plist_path.map(|p| p.display().to_string()),
        installed,
        active,
        enabled: installed,
        running_under_daemon,
        detail,
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn update_unit_executable_if_installed(new_exe: &Path) -> Result<bool> {
    if cfg!(test) {
        return Ok(false);
    }
    let plist_path = service_plist_path()?;
    if !plist_path.is_file() {
        return Ok(false);
    }
    let canonical = new_exe.canonicalize().unwrap_or_else(|_| new_exe.to_path_buf());
    let contents = std::fs::read_to_string(&plist_path)?;
    let Some(array_pos) = contents.find("<key>ProgramArguments</key>") else {
        return Ok(false);
    };
    let rest = &contents[array_pos..];
    let Some(start_tag_rel) = rest.find("<string>") else {
        return Ok(false);
    };
    let val_start = array_pos + start_tag_rel + "<string>".len();
    let Some(end_tag_rel) = contents[val_start..].find("</string>") else {
        return Ok(false);
    };
    let val_end = val_start + end_tag_rel;
    let escaped = xml_escape(&canonical.to_string_lossy());
    if &contents[val_start..val_end] == escaped {
        return Ok(false);
    }
    let mut updated = String::with_capacity(contents.len() + 32);
    updated.push_str(&contents[..val_start]);
    updated.push_str(&escaped);
    updated.push_str(&contents[val_end..]);
    std::fs::write(&plist_path, updated)?;
    Ok(true)
}

#[cfg(target_os = "macos")]
pub(crate) fn sync_unit_if_installed(host: &str, port: u16, wasmline_home: &Path) -> Result<bool> {
    sync_unit_if_installed_with_exe(host, port, wasmline_home, None)
}

#[cfg(target_os = "macos")]
pub(crate) fn sync_unit_if_installed_with_exe(
    host: &str,
    port: u16,
    wasmline_home: &Path,
    exe_override: Option<&Path>,
) -> Result<bool> {
    if cfg!(test) {
        return Ok(false);
    }
    let plist_path = service_plist_path()?;
    if !plist_path.is_file() {
        return Ok(false);
    }
    write_macos_plist(host, port, wasmline_home, exe_override)?;
    Ok(true)
}

#[cfg(target_os = "macos")]
pub(crate) fn install_service(host: &str, port: u16, wasmline_home: &Path, start_now: bool) -> Result<PathBuf> {
    if cfg!(test) {
        bail!("daemon install is disabled during unit tests");
    }
    let plist_path = write_macos_plist(host, port, wasmline_home, None)?;
    if start_now {
        let (domain, target) = macos_domains()?;
        let plist_string = plist_path.to_string_lossy().to_string();
        let _ = run_quiet("launchctl", &["bootout", &target]);
        run_checked("launchctl", &["bootstrap", &domain, &plist_string])?;
    }
    Ok(plist_path)
}

#[cfg(target_os = "macos")]
pub(crate) fn set_autostart(enabled: bool) -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let path = service_plist_path()?;
    if !path.is_file() {
        bail!("launchd plist is not installed");
    }
    let content = std::fs::read_to_string(&path)?;
    let next = if enabled {
        content.replace("<key>RunAtLoad</key><false/>", "<key>RunAtLoad</key><true/>")
    } else {
        content.replace("<key>RunAtLoad</key><true/>", "<key>RunAtLoad</key><false/>")
    };
    std::fs::write(&path, next)?;
    Ok(())
}

#[cfg(target_os = "macos")]
pub(crate) fn uninstall_service() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let (_, target) = macos_domains()?;
    let _ = run_quiet("launchctl", &["bootout", &target]);
    let path = service_plist_path()?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub(crate) fn uninstall_service_keep_running() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let path = service_plist_path()?;
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub(crate) fn start_service() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let (domain, _) = macos_domains()?;
    let plist_string = service_plist_path()?.to_string_lossy().to_string();
    run_checked("launchctl", &["bootstrap", &domain, &plist_string])
}

#[cfg(target_os = "macos")]
pub(crate) fn stop_service() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let (_, target) = macos_domains()?;
    run_checked("launchctl", &["bootout", &target])
}

#[cfg(target_os = "macos")]
pub(crate) fn restart_service() -> Result<()> {
    if cfg!(test) {
        return Ok(());
    }
    let (domain, target) = macos_domains()?;
    let _ = run_quiet("launchctl", &["bootout", &target]);
    let plist_string = service_plist_path()?.to_string_lossy().to_string();
    run_checked("launchctl", &["bootstrap", &domain, &plist_string])
}

#[cfg(target_os = "macos")]
pub(crate) fn daemon_action(action: DaemonAction) -> Result<()> {
    match action {
        DaemonAction::Install(options) => {
            let (host, port, home) = resolve_install_endpoint(options.host, options.port, options.wasmline_home);
            let plist_path = install_service(&host, port, &home, true)?;
            println!("installed and started {MACOS_LABEL} ({})", plist_path.display());
        }
        DaemonAction::Uninstall => {
            uninstall_service()?;
            println!("removed {MACOS_LABEL}");
        }
        DaemonAction::Start => start_service()?,
        DaemonAction::Stop => stop_service()?,
        DaemonAction::Restart => restart_service()?,
        DaemonAction::Status => {
            let (_, target) = macos_domains()?;
            let status = ProcessCommand::new("launchctl")
                .args(["print", &target])
                .status()?;
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub(crate) fn restart_if_active() -> Result<bool> {
    let status = inspect_status();
    if !status.active {
        return Ok(false);
    }
    restart_service()?;
    Ok(true)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn inspect_status() -> DaemonStatus {
    DaemonStatus {
        supported: false,
        manager: "unsupported".into(),
        unit_name: "wasmline-ui".into(),
        unit_path: None,
        installed: false,
        active: false,
        enabled: false,
        running_under_daemon: false,
        detail: "Background user service management is supported on Linux (systemd --user) and macOS (launchd)".into(),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn update_unit_executable_if_installed(_new_exe: &Path) -> Result<bool> {
    Ok(false)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn sync_unit_if_installed(_host: &str, _port: u16, _wasmline_home: &Path) -> Result<bool> {
    Ok(false)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn sync_unit_if_installed_with_exe(
    _host: &str,
    _port: u16,
    _wasmline_home: &Path,
    _exe_override: Option<&Path>,
) -> Result<bool> {
    Ok(false)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn install_service(_host: &str, _port: u16, _wasmline_home: &Path, _start_now: bool) -> Result<PathBuf> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn set_autostart(_enabled: bool) -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn uninstall_service() -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn uninstall_service_keep_running() -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn start_service() -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn stop_service() -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn restart_service() -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn daemon_action(_action: DaemonAction) -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)");
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn restart_if_active() -> Result<bool> {
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewrites_linux_unit_exec_start_while_preserving_host_port_and_home() {
        let unit = "[Unit]\nDescription=wasmline-ui\n\n[Service]\nExecStart=/usr/bin/wasmline-ui serve --host 0.0.0.0 --port 9000\nRestart=on-failure\nEnvironment=WASMLINE_HOME=/home/demo/.wasmline\n";
        let updated = rewrite_linux_unit_exec_start(unit, Path::new("/home/demo/.local/bin/wasmline-ui")).unwrap();
        assert!(updated.contains("ExecStart=/home/demo/.local/bin/wasmline-ui serve --host 0.0.0.0 --port 9000"));
        assert!(updated.contains("Environment=WASMLINE_HOME=/home/demo/.wasmline"));
        assert!(rewrite_linux_unit_exec_start(&updated, Path::new("/home/demo/.local/bin/wasmline-ui")).is_none());
    }
}
