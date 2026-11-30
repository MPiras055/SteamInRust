//! Linux: a tarball with an install script, an AppImage (when `appimagetool`
//! is around) and SHA256SUMS-linux.txt, in target/package/dist.
//!
//! `SIR_BINARY` points at an already built `steam-rs` to package (to try this
//! without a release build); otherwise the release build is made here.

use super::{Result, copy, root, version};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const DESKTOP: &str = "[Desktop Entry]
Type=Application
Name=SteamInRust
Comment=A Steam client
Exec=@EXEC@
Icon=steaminrust
Terminal=false
Categories=Game;
StartupWMClass=steaminrust
";

/// Copies the files to ~/.local (or `PREFIX`), refreshing the caches the
/// desktop reads: without the icon cache an icon added later isn't seen.
const INSTALL_SH: &str = r#"#!/bin/sh
# Installs SteamInRust for your user (PREFIX=/usr/local for everyone, as root).
#   ./install.sh              install
#   ./install.sh --uninstall  remove
set -eu
prefix="${PREFIX:-$HOME/.local}"
here=$(cd "$(dirname "$0")" && pwd)
apps="$prefix/share/applications"
icons="$prefix/share/icons/hicolor"

refresh() {
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$apps" 2>/dev/null || true
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$icons" 2>/dev/null || true
}

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$prefix/bin/steam-rs" "$apps/steaminrust.desktop" "$icons/256x256/apps/steaminrust.png"
  refresh
  echo "SteamInRust removed. Your settings in ~/.config/steaminrust are kept."
  exit 0
fi

install -Dm755 "$here/steam-rs" "$prefix/bin/steam-rs"
install -Dm644 "$here/steaminrust.png" "$icons/256x256/apps/steaminrust.png"
mkdir -p "$apps"
sed "s|^Exec=.*|Exec=\"$prefix/bin/steam-rs\"|" "$here/steaminrust.desktop" > "$apps/steaminrust.desktop"
refresh
echo "SteamInRust installed in $prefix. Start it from your applications menu."
"#;

pub fn package() -> Result {
    let root = root();
    let version = version(&root)?;
    println!("Packaging SteamInRust {version} for Linux");
    let pkg = root.join("target").join("package");
    let dist = pkg.join("dist");
    let _ = fs::remove_dir_all(&pkg);
    fs::create_dir_all(&dist).map_err(|e| e.to_string())?;

    let binary = match std::env::var_os("SIR_BINARY") {
        Some(b) => PathBuf::from(b),
        None => {
            super::cargo(&root, &["build", "--release", "-p", "steam-rs"], &[], None)?;
            root.join("target").join("release").join("steam-rs")
        }
    };
    if !binary.is_file() {
        return Err(format!("{} not found", binary.display()));
    }

    // The tarball: one folder with everything and the install script.
    let name = format!("SteamInRust-{version}-linux-x86_64");
    let stage = pkg.join("stage").join(&name);
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    copy(&binary, &stage.join("steam-rs"))?;
    copy(&root.join("assets").join("icon-256.png"), &stage.join("steaminrust.png"))?;
    copy(&root.join("LICENSE"), &stage.join("LICENSE"))?;
    copy(&root.join("README.md"), &stage.join("README.md"))?;
    fs::write(stage.join("steaminrust.desktop"), DESKTOP.replace("@EXEC@", "steam-rs")).map_err(|e| e.to_string())?;
    write_executable(&stage.join("install.sh"), INSTALL_SH)?;
    make_executable(&stage.join("steam-rs"))?;
    let tarball = dist.join(format!("{name}.tar.gz"));
    run(Command::new("tar").arg("--owner=0").arg("--group=0").arg("--sort=name").arg("-czf").arg(&tarball).arg("-C").arg(stage.parent().unwrap()).arg(&name))?;

    appimage(&pkg, &dist, &version, &binary, &root)?;

    // LF line endings and no BOM, like sha256sum writes.
    let mut files: Vec<_> = fs::read_dir(&dist).map_err(|e| e.to_string())?.flatten().map(|e| e.path()).collect();
    files.sort();
    let mut sums = String::new();
    for f in &files {
        let bytes = fs::read(f).map_err(|e| e.to_string())?;
        let hash: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        let file = f.file_name().unwrap().to_string_lossy();
        sums.push_str(&format!("{hash}  {file}\n"));
        println!("{file:<48} {:>7.1} MB", bytes.len() as f64 / 1_048_576.0);
    }
    fs::write(dist.join("SHA256SUMS-linux.txt"), sums).map_err(|e| e.to_string())?;
    println!("Done: {}", dist.display());
    Ok(())
}

/// `SteamInRust-<version>-x86_64.AppImage`, if `appimagetool` (APPIMAGETOOL
/// or on PATH) is there. It doesn't bundle libraries: the computer needs GTK 3.
fn appimage(pkg: &Path, dist: &Path, version: &str, binary: &Path, root: &Path) -> Result {
    let tool = std::env::var_os("APPIMAGETOOL").map(PathBuf::from).or_else(|| which("appimagetool"));
    let Some(tool) = tool else {
        eprintln!("note: no appimagetool (set APPIMAGETOOL or put it on PATH): skipping the AppImage.");
        return Ok(());
    };
    let dir = pkg.join("SteamInRust.AppDir");
    fs::create_dir_all(dir.join("usr").join("bin")).map_err(|e| e.to_string())?;
    copy(binary, &dir.join("usr").join("bin").join("steam-rs"))?;
    make_executable(&dir.join("usr").join("bin").join("steam-rs"))?;
    copy(&root.join("assets").join("icon-256.png"), &dir.join("steaminrust.png"))?;
    copy(&root.join("assets").join("icon-256.png"), &dir.join(".DirIcon"))?;
    fs::write(dir.join("steaminrust.desktop"), DESKTOP.replace("@EXEC@", "steam-rs")).map_err(|e| e.to_string())?;
    write_executable(&dir.join("AppRun"), "#!/bin/sh\nexec \"$(dirname \"$(readlink -f \"$0\")\")/usr/bin/steam-rs\" \"$@\"\n")?;
    let out = dist.join(format!("SteamInRust-{version}-x86_64.AppImage"));
    // Without FUSE (CI, containers) the tool unpacks itself and runs from there.
    run(Command::new(tool).arg("--appimage-extract-and-run").arg(&dir).arg(&out).env("ARCH", "x86_64"))
}

fn which(program: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(program)).find(|p| p.is_file())
}

fn run(cmd: &mut Command) -> Result {
    let status = cmd.status().map_err(|e| format!("{:?}: {e}", cmd.get_program()))?;
    if status.success() { Ok(()) } else { Err(format!("{:?} failed ({status})", cmd.get_program())) }
}

fn write_executable(path: &Path, text: &str) -> Result {
    fs::write(path, text).map_err(|e| e.to_string())?;
    make_executable(path)
}

fn make_executable(path: &Path) -> Result {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())
}
