//! Steam Play on Linux: finding Proton (the copies in Steam's libraries and
//! in `compatibilitytools.d`, such as GE-Proton) and a system Wine.

use super::{Kind, Runner};
use std::path::{Path, PathBuf};

/// Runners on this computer, best first: custom-installed Proton (GE), the
/// numbered Proton releases newest first, Proton Experimental, then Wine.
pub(super) fn scan(custom: Option<PathBuf>) -> Vec<Runner> {
    let mut found: Vec<(Rank, Runner)> = Vec::new();
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut tool_dirs: Vec<PathBuf> = Vec::new();
    let mut library_dirs: Vec<PathBuf> = Vec::new();
    if let Some(root) = local::find_steam_root() {
        library_dirs.extend(local::library_folders(&root).unwrap_or_else(|_| vec![root.clone()]));
        tool_dirs.push(root.join("compatibilitytools.d"));
    }
    if let Some(home) = &home {
        tool_dirs.push(home.join(".steam/root/compatibilitytools.d"));
        tool_dirs.push(home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/compatibilitytools.d"));
    }
    tool_dirs.push(PathBuf::from("/usr/share/steam/compatibilitytools.d"));
    for lib in &library_dirs {
        collect(&lib.join("steamapps").join("common"), true, &mut found);
    }
    for dir in &tool_dirs {
        collect(dir, false, &mut found);
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let mut out: Vec<Runner> = Vec::new();
    for (_, r) in found {
        // The same folder reached by two paths (a symlinked Steam folder).
        let real = std::fs::canonicalize(&r.wine).unwrap_or_else(|_| r.wine.clone());
        if !out.iter().any(|o| o.id == r.id || std::fs::canonicalize(&o.wine).ok().as_ref() == Some(&real)) {
            out.push(r);
        }
    }
    for p in ["/usr/bin/wine", "/usr/local/bin/wine", "/usr/bin/wine64"] {
        let wine = PathBuf::from(p);
        if wine.is_file() && !out.iter().any(|r| r.kind == Kind::Wine) {
            out.push(Runner { id: "wine-system".into(), name: "Wine".into(), kind: Kind::Wine, wine });
        }
    }
    if let Some(c) = custom {
        let proton = if c.is_dir() { c.join("proton") } else { c.clone() };
        let is_proton = proton.file_name().is_some_and(|n| n == "proton");
        if proton.is_file() {
            let name = proton.parent().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let kind = if is_proton { Kind::Proton } else { Kind::Wine };
            let label = if is_proton { name } else { c.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() };
            out.insert(0, Runner { id: "custom".into(), name: format!("{} ({label})", if is_proton { "Proton" } else { "Wine" }), kind, wine: proton });
        }
    }
    out
}

/// Order: custom tools (GE) first, numbered Proton by version, Experimental.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Rank(u8, std::cmp::Reverse<Vec<u32>>);

/// Proton folders in `dir`. In Steam's `common` folder only `Proton …`
/// ones count (it holds the games too).
fn collect(dir: &Path, official: bool, out: &mut Vec<(Rank, Runner)>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let proton = e.path().join("proton");
        if (official && !name.starts_with("Proton")) || !proton.is_file() {
            continue;
        }
        let experimental = name.to_lowercase().contains("experimental");
        let group = if !official && !experimental { 0 } else if experimental { 2 } else { 1 };
        let id: String = format!("proton-{}", name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>());
        out.push((Rank(group, std::cmp::Reverse(version(&name))), Runner { id, name, kind: Kind::Proton, wine: proton }));
    }
}

/// The numbers in a name ("GE-Proton9-27" -> [9, 27]), to sort by version.
fn version(name: &str) -> Vec<u32> {
    name.split(|c: char| !c.is_ascii_digit()).filter_map(|p| p.parse().ok()).collect()
}

/// A command that runs a Windows program through Proton and ends when every
/// program in the prefix has ended, which is what Steam's "reaper" does.
/// `proton waitforexitandrun` alone returns once the program it started is
/// done, while the game it started may still be running, which would read as
/// the game having quit; so after it, wait for the prefix's wineserver to go
/// (it stays up while anything in the prefix runs). Callers add the program
/// and its arguments, which come after the three set here.
pub(super) fn proton_command(runner: &Runner, prefix: &Path) -> std::process::Command {
    const SCRIPT: &str = r#"proton=$1; server=$2; prefix=$3; entry=$4; shift 4
if [ -n "$entry" ]; then
  "$entry" --verb=waitforexitandrun -- "$proton" waitforexitandrun "$@"
else
  "$proton" waitforexitandrun "$@"
fi
status=$?
[ -x "$server" ] && WINEPREFIX="$prefix" "$server" -w
exit $status"#;
    let libraries = library_dirs();
    let proton_dir = runner.wine.parent().map(Path::to_path_buf).unwrap_or_default();
    // Like the Steam client: Proton starts inside the Steam Linux Runtime it
    // asks for (its libraries, not this system's). Without it installed, or
    // with STEAMINRUST_NO_RUNTIME set, Proton runs on the system itself.
    let runtime = if std::env::var_os("STEAMINRUST_NO_RUNTIME").is_some() { None } else { runtime_entry(&proton_dir, &libraries) };
    let server = runner.wine.with_file_name("files").join("bin").join("wineserver");
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c").arg(SCRIPT).arg("sh").arg(&runner.wine).arg(server).arg(prefix).arg(runtime.as_deref().unwrap_or(Path::new("")));
    cmd.env("STEAM_COMPAT_DATA_PATH", data_dir(prefix)).env("STEAM_COMPAT_CLIENT_INSTALL_PATH", client_dir());
    if let Some(entry) = &runtime {
        // What the container may see: the tools it runs and the libraries.
        let mut tools = vec![proton_dir.clone()];
        tools.extend(entry.parent().map(Path::to_path_buf));
        cmd.env("STEAM_COMPAT_TOOL_PATHS", join_paths(&tools)).env("STEAM_COMPAT_LIBRARY_PATHS", join_paths(&libraries));
    }
    if std::env::var_os("WINEDEBUG").is_none() {
        cmd.env("WINEDEBUG", "-all");
    }
    cmd
}

fn join_paths(paths: &[PathBuf]) -> String {
    paths.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>().join(":")
}

/// Steam's library folders (the Steam folder itself included).
fn library_dirs() -> Vec<PathBuf> {
    let Some(root) = local::find_steam_root() else { return Vec::new() };
    local::library_folders(&root).unwrap_or_else(|_| vec![root])
}

/// The app id of the runtime a Proton's `toolmanifest.vdf` asks for.
fn required_runtime(proton_dir: &Path) -> Option<u32> {
    let manifest = vdf::parse(&std::fs::read_to_string(proton_dir.join("toolmanifest.vdf")).ok()?).ok()?;
    manifest.path(&["manifest"])?.str("require_tool_appid")?.trim().parse().ok()
}

/// The entry point of the Steam Linux Runtime a Proton asks for in its
/// `toolmanifest.vdf` (`require_tool_appid`: sniper, soldier, Runtime 4.0…),
/// from whichever library has it installed.
fn runtime_entry(proton_dir: &Path, libraries: &[PathBuf]) -> Option<PathBuf> {
    let id = required_runtime(proton_dir)?.to_string();
    libraries.iter().find_map(|lib| {
        let steamapps = lib.join("steamapps");
        let acf = vdf::parse(&std::fs::read_to_string(steamapps.join(format!("appmanifest_{id}.acf"))).ok()?).ok()?;
        let dir = acf.path(&["AppState"])?.str("installdir")?.to_string();
        // A folder name, never a path out of the library.
        if dir.is_empty() || dir.contains(['/', '\\']) || dir == ".." {
            return None;
        }
        let entry = steamapps.join("common").join(dir).join("_v2-entry-point");
        entry.is_file().then_some(entry)
    })
}

/// The folder Proton keeps its prefix in (the game's `pfx` is inside it).
pub(super) fn data_dir(prefix: &Path) -> PathBuf {
    prefix.parent().unwrap_or(prefix).to_path_buf()
}

/// Tools Steam gives to everyone, that Steam Play uses: (app id, name, is a
/// Proton, the Steam Linux Runtime it needs). Proton runs inside its runtime.
const TOOLS: &[(u32, &str, bool, u32)] = &[
    (3658110, "Proton 10.0", true, 1628350),
    (1493710, "Proton Experimental", true, 4183110),
    (1628350, "Steam Linux Runtime 3.0 (sniper)", false, 0),
    (4183110, "Steam Linux Runtime 4.0", false, 0),
    (1391110, "Steam Linux Runtime 2.0 (soldier)", false, 0),
];

/// Older Proton releases and Proton Hotfix, by app id. Written from memory,
/// so none of these is trusted: the settings page only offers one when
/// Steam itself names that app "Proton …", and the installer refuses
/// anything that isn't a Steam tool. Which runtime each needs is read from
/// the Proton once it's installed.
const CANDIDATES: &[(u32, &str)] = &[
    (2805730, "Proton 9.0"),
    (2348590, "Proton 8.0"),
    (1887720, "Proton 7.0"),
    (1580130, "Proton 6.3"),
    (1420170, "Proton 5.13"),
    (1245040, "Proton 5.0"),
    (2180100, "Proton Hotfix"),
];

/// The app ids of [`CANDIDATES`], to ask Steam for their names.
pub(super) fn candidate_ids() -> Vec<u32> {
    CANDIDATES.iter().map(|c| c.0).collect()
}

/// The tools above and whether each is installed in one of Steam's libraries.
pub(super) fn tools() -> Vec<super::Tool> {
    let libraries = library_dirs();
    TOOLS
        .iter()
        .map(|&(app_id, name, proton, needs)| super::Tool { app_id, name: name.to_string(), installed: tool_installed(app_id, &libraries), proton, needs: (needs != 0).then_some(needs), confirmed: true })
        .chain(CANDIDATES.iter().map(|&(app_id, name)| super::Tool { app_id, name: name.to_string(), installed: tool_installed(app_id, &libraries), proton: true, needs: None, confirmed: false }))
        .collect()
}

/// The runtime a Proton in `proton_dir` asks for that isn't installed yet.
pub(super) fn missing_runtime(proton_dir: &Path) -> Option<u32> {
    let id = required_runtime(proton_dir)?;
    (!tool_installed(id, &library_dirs())).then_some(id)
}

/// Is app `id` installed: an app manifest naming a folder that exists.
fn tool_installed(id: u32, libraries: &[PathBuf]) -> bool {
    libraries.iter().any(|lib| {
        let steamapps = lib.join("steamapps");
        let Some(acf) = std::fs::read_to_string(steamapps.join(format!("appmanifest_{id}.acf"))).ok().and_then(|t| vdf::parse(&t).ok()) else { return false };
        let Some(dir) = acf.path(&["AppState"]).and_then(|a| a.str("installdir")).map(str::to_string) else { return false };
        !dir.is_empty() && !dir.contains(['/', '\\']) && dir != ".." && steamapps.join("common").join(dir).is_dir()
    })
}

/// What Proton calls the Steam folder (`STEAM_COMPAT_CLIENT_INSTALL_PATH`).
pub(super) fn client_dir() -> PathBuf {
    local::find_steam_root().unwrap_or_else(|| crate::store::config_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(dir: &Path, name: &str) {
        std::fs::create_dir_all(dir.join(name)).unwrap();
        std::fs::write(dir.join(name).join("proton"), "#!/usr/bin/env python3\n").unwrap();
    }

    #[test]
    fn proton_is_found_and_ordered() {
        let root = std::env::temp_dir().join(format!("sir-proton-{}", std::process::id()));
        let common = root.join("steamapps").join("common");
        tool(&common, "Proton 9.0");
        tool(&common, "Proton 10.0");
        tool(&common, "Proton - Experimental");
        std::fs::create_dir_all(common.join("Some Game")).unwrap(); // not a runner
        let tools = root.join("compatibilitytools.d");
        tool(&tools, "GE-Proton9-27");
        let mut found = Vec::new();
        collect(&common, true, &mut found);
        collect(&tools, false, &mut found);
        found.sort_by(|a, b| a.0.cmp(&b.0));
        let names: Vec<_> = found.iter().map(|(_, r)| r.name.as_str()).collect();
        assert_eq!(names, ["GE-Proton9-27", "Proton 10.0", "Proton 9.0", "Proton - Experimental"]);
        assert!(found.iter().all(|(_, r)| r.kind == Kind::Proton));
        assert_eq!(found[1].1.id, "proton-proton-10-0");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Needs Proton installed (`cargo test -p client -- --ignored proton_runs`).
    #[test]
    #[ignore]
    fn proton_runs_a_program_here() {
        let runners = scan(None);
        let runner = runners.iter().find(|r| r.kind == Kind::Proton).expect("no Proton installed");
        println!("using {} ({})", runner.name, runner.wine.display());
        let root = std::env::temp_dir().join(format!("sir-proton-run-{}", std::process::id()));
        let prefix = super::super::prefix_for(runner, 0).map(|_| root.join("data").join("pfx")).unwrap();
        super::super::ensure_prefix(runner, &prefix).expect("prefix");
        assert!(prefix.join("system.reg").is_file());
        // A Windows program through the same command the launcher builds
        // (Proton doesn't pass a console program's output on, so it leaves a file;
        // the command blocks until the program has finished).
        let status = super::super::wine_command(runner, &prefix).args(["cmd", "/c", "echo ran > C:\\marker.txt"]).status().unwrap();
        assert!(status.success());
        let marker = prefix.join("drive_c").join("marker.txt");
        assert!(marker.is_file(), "the Windows program didn't run");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_proton_finds_the_runtime_it_asks_for() {
        let root = std::env::temp_dir().join(format!("sir-runtime-{}", std::process::id()));
        let steamapps = root.join("steamapps");
        let proton = steamapps.join("common").join("Proton 10.0");
        std::fs::create_dir_all(&proton).unwrap();
        std::fs::write(proton.join("toolmanifest.vdf"), "\"manifest\"\n{\n \"commandline\" \"/proton %verb%\"\n \"require_tool_appid\" \"1628350\"\n}\n").unwrap();
        let libs = [root.clone()];
        assert_eq!(runtime_entry(&proton, &libs), None, "runtime not installed");
        let rt = steamapps.join("common").join("SteamLinuxRuntime_sniper");
        std::fs::create_dir_all(&rt).unwrap();
        std::fs::write(rt.join("_v2-entry-point"), "").unwrap();
        std::fs::write(steamapps.join("appmanifest_1628350.acf"), "\"AppState\"\n{\n \"installdir\" \"SteamLinuxRuntime_sniper\"\n}\n").unwrap();
        assert_eq!(runtime_entry(&proton, &libs), Some(rt.join("_v2-entry-point")));
        // An install folder that tries to leave the library is refused.
        std::fs::write(steamapps.join("appmanifest_1628350.acf"), "\"AppState\"\n{\n \"installdir\" \"../x\"\n}\n").unwrap();
        assert_eq!(runtime_entry(&proton, &libs), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn versions_are_read_from_names() {
        assert_eq!(version("GE-Proton9-27"), vec![9, 27]);
        assert_eq!(version("Proton 10.0"), vec![10, 0]);
        assert!(version("Proton - Experimental").is_empty());
    }
}
