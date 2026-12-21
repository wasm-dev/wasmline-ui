//! Existing user-service commands; no service action is executed during refactoring.

use std::path::PathBuf;
use std::process::Command as ProcessCommand;

use anyhow::{anyhow, bail, Context, Result};
use crate::config::DaemonAction;

fn run_checked(program: &str, args: &[&str]) -> Result<()> {
    let status = ProcessCommand::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to run {program}"))?;
    if !status.success() {
        bail!("{program} {} failed with {status}", args.join(" "));
    }
    Ok(())
}

fn run_quiet(program: &str, args: &[&str]) -> Result<bool> {
    let status = ProcessCommand::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to run {program}"))?;
    Ok(status.success())
}

#[cfg(target_os = "linux")]
fn service_unit_path() -> Result<PathBuf> {
    let home = std::env::var_os("HOME").ok_or_else(|| anyhow!("HOME is not set"))?;
    Ok(PathBuf::from(home).join(".config/systemd/user/wasmline-ui.service"))
}

#[cfg(target_os = "linux")]
pub(crate) fn daemon_action(action: DaemonAction) -> Result<()> {
    const UNIT: &str = "wasmline-ui.service";
    match action {
        DaemonAction::Install(options) => {
            let exe = std::env::current_exe()?.canonicalize()?;
            let home = options
                .wasmline_home
                .or_else(|| std::env::var_os("WASMLINE_HOME").map(PathBuf::from))
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".wasmline")
                });
            let unit_path = service_unit_path()?;
            if let Some(parent) = unit_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let unit = format!(
                "[Unit]\nDescription=wasmline-ui\nAfter=network.target\n\n[Service]\nExecStart={} serve --host {} --port {}\nRestart=on-failure\nEnvironment=WASMLINE_HOME={}\n\n[Install]\nWantedBy=default.target\n",
                exe.display(),
                options.host,
                options.port,
                home.display()
            );
            std::fs::write(&unit_path, unit)?;
            run_checked("systemctl", &["--user", "daemon-reload"])?;
            run_checked("systemctl", &["--user", "enable", "--now", UNIT])?;
            println!(
                "installed and started {UNIT} ({}), logs: journalctl --user -u {UNIT}",
                unit_path.display()
            );
        }
        DaemonAction::Uninstall => {
            let _ = run_quiet("systemctl", &["--user", "disable", "--now", UNIT]);
            let path = service_unit_path()?;
            if path.exists() {
                std::fs::remove_file(path)?;
            }
            let _ = run_checked("systemctl", &["--user", "daemon-reload"]);
            println!("removed {UNIT}");
        }
        DaemonAction::Start => run_checked("systemctl", &["--user", "start", UNIT])?,
        DaemonAction::Stop => run_checked("systemctl", &["--user", "stop", UNIT])?,
        DaemonAction::Restart => run_checked("systemctl", &["--user", "restart", UNIT])?,
        DaemonAction::Status => {
            let status = ProcessCommand::new("systemctl")
                .args(["--user", "status", "--no-pager", UNIT])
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
    const UNIT: &str = "wasmline-ui.service";
    let active = ProcessCommand::new("systemctl")
        .args(["--user", "is-active", "--quiet", UNIT])
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if !active {
        return Ok(false);
    }
    run_checked("systemctl", &["--user", "restart", UNIT])?;
    Ok(true)
}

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
pub(crate) fn daemon_action(action: DaemonAction) -> Result<()> {
    const LABEL: &str = "dev.wasmline.ui";
    let uid_output = ProcessCommand::new("id").arg("-u").output()?;
    let uid = String::from_utf8_lossy(&uid_output.stdout).trim().to_string();
    let domain_target = format!("gui/{uid}/{LABEL}");
    let domain = format!("gui/{uid}");
    match action {
        DaemonAction::Install(options) => {
            let exe = std::env::current_exe()?.canonicalize()?;
            let home = options
                .wasmline_home
                .or_else(|| std::env::var_os("WASMLINE_HOME").map(PathBuf::from))
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".wasmline")
                });
            let plist_path = service_plist_path()?;
            if let Some(parent) = plist_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let log_path = PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join("Library/Logs/wasmline-ui.log");
            let plist = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n<key>Label</key><string>{LABEL}</string>\n<key>ProgramArguments</key>\n<array>\n<string>{}</string>\n<string>serve</string>\n<string>--host</string>\n<string>{}</string>\n<string>--port</string>\n<string>{}</string>\n</array>\n<key>RunAtLoad</key><true/>\n<key>KeepAlive</key><true/>\n<key>EnvironmentVariables</key>\n<dict>\n<key>WASMLINE_HOME</key><string>{}</string>\n</dict>\n<key>StandardOutPath</key><string>{}</string>\n<key>StandardErrorPath</key><string>{}</string>\n</dict>\n</plist>\n",
                xml_escape(&exe.to_string_lossy()),
                xml_escape(&options.host),
                options.port,
                xml_escape(&home.to_string_lossy()),
                xml_escape(&log_path.to_string_lossy()),
                xml_escape(&log_path.to_string_lossy()),
            );
            std::fs::write(&plist_path, plist)?;
            let plist_string = plist_path.to_string_lossy().to_string();
            let _ = run_quiet("launchctl", &["bootout", &domain_target]);
            run_checked("launchctl", &["bootstrap", &domain, &plist_string])?;
            println!("installed and started {LABEL} ({})", plist_path.display());
        }
        DaemonAction::Uninstall => {
            let _ = run_quiet("launchctl", &["bootout", &domain_target]);
            let path = service_plist_path()?;
            if path.exists() {
                std::fs::remove_file(path)?;
            }
            println!("removed {LABEL}");
        }
        DaemonAction::Start => {
            let plist_string = service_plist_path()?.to_string_lossy().to_string();
            run_checked("launchctl", &["bootstrap", &domain, &plist_string])?;
        }
        DaemonAction::Stop => run_checked("launchctl", &["bootout", &domain_target])?,
        DaemonAction::Restart => {
            let _ = run_quiet("launchctl", &["bootout", &domain_target]);
            let plist_string = service_plist_path()?.to_string_lossy().to_string();
            run_checked("launchctl", &["bootstrap", &domain, &plist_string])?;
        }
        DaemonAction::Status => {
            let status = ProcessCommand::new("launchctl")
                .args(["print", &domain_target])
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
    const LABEL: &str = "dev.wasmline.ui";
    let uid_output = ProcessCommand::new("id").arg("-u").output()?;
    let uid = String::from_utf8_lossy(&uid_output.stdout).trim().to_string();
    let domain_target = format!("gui/{uid}/{LABEL}");
    let active = ProcessCommand::new("launchctl")
        .args(["print", &domain_target])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if !active {
        return Ok(false);
    }
    daemon_action(DaemonAction::Restart)?;
    Ok(true)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn daemon_action(_action: DaemonAction) -> Result<()> {
    bail!("daemon management is currently supported on Linux (systemd --user) and macOS (launchd)");
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) fn restart_if_active() -> Result<bool> {
    Ok(false)
}
