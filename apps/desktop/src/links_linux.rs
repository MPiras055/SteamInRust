//! Linux: which program opens `steam://` links is the desktop's default for
//! the `x-scheme-handler/steam` type, set with xdg-mime and a .desktop file
//! of ours.

use std::path::PathBuf;
use std::process::Command;

const MIME: &str = "x-scheme-handler/steam";
const DESKTOP: &str = "steaminrust-url.desktop";

fn xdg(args: &[&str]) -> Option<String> {
    let out = Command::new("xdg-mime").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn desktop_file() -> Option<PathBuf> {
    Some(directories::BaseDirs::new()?.data_dir().join("applications").join(DESKTOP))
}

fn current_handler() -> Option<String> {
    xdg(&["query", "default", MIME]).filter(|h| !h.is_empty())
}

pub fn is_default_handler() -> bool {
    current_handler().as_deref() == Some(DESKTOP)
}

/// A path in a .desktop `Exec=` line: quoted, with the characters the format
/// treats specially escaped.
fn exec_quoted(path: &str) -> String {
    let mut out = String::from("\"");
    for c in path.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            out.push('\\');
        }
        if c == '%' {
            out.push('%');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// Make SteamInRust open `steam://` links (remembers the old handler first).
pub fn register() -> Result<(), String> {
    let file = desktop_file().ok_or("no home folder")?;
    if let Some(old) = current_handler().filter(|h| h != DESKTOP) {
        let _ = std::fs::create_dir_all(client::store::config_dir());
        let _ = std::fs::write(super::config_backup(), old);
    }
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=SteamInRust\nComment=Opens steam:// links\nExec={} %u\nNoDisplay=true\nTerminal=false\nMimeType={MIME};\n",
        exec_quoted(&super::exe())
    );
    std::fs::create_dir_all(file.parent().ok_or("no applications folder")?).map_err(|e| e.to_string())?;
    std::fs::write(&file, text).map_err(|e| e.to_string())?;
    if let Some(dir) = file.parent() {
        let _ = Command::new("update-desktop-database").arg(dir).output();
    }
    xdg(&["default", DESKTOP, MIME]).map(|_| ()).ok_or_else(|| "xdg-mime refused the change".to_string())
}

/// Give `steam://` links back to whatever handled them before.
pub fn unregister() -> Result<(), String> {
    let old = std::fs::read_to_string(super::config_backup()).ok().map(|o| o.trim().to_string()).filter(|o| !o.is_empty() && o != DESKTOP);
    // Nothing saved: the official client's launcher, if it's installed.
    let back = old.unwrap_or_else(|| "steam.desktop".into());
    let result = xdg(&["default", &back, MIME]).map(|_| ()).ok_or_else(|| "xdg-mime refused the change".to_string());
    if let Some(file) = desktop_file() {
        let _ = std::fs::remove_file(&file);
        if let Some(dir) = file.parent() {
            let _ = Command::new("update-desktop-database").arg(dir).output();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::exec_quoted;

    #[test]
    fn exec_paths_are_quoted_and_escaped() {
        assert_eq!(exec_quoted("/opt/Steam In Rust/steam-rs"), "\"/opt/Steam In Rust/steam-rs\"");
        assert_eq!(exec_quoted("/a\"b$c%d"), "\"/a\\\"b\\$c%%d\"");
    }
}
