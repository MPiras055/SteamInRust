<p align="center">
  <img src="docs/media/en/banner.png" alt="SteamInRust: the Steam client, rebuilt in Rust" width="100%">
</p>

<p align="center">
  <a href="#screenshots"><b>Screenshots</b></a> ·
  <a href="#download"><b>Download</b></a> ·
  <a href="#performance"><b>Benchmarks</b></a> ·
  <a href="#is-it-safe-to-use"><b>Safety</b></a> ·
  <a href="docs/parity.md"><b>Parity</b></a> ·
  <a href="CHANGELOG.md"><b>Changelog</b></a> ·
  <a href="https://boosty.to/32tq"><b>Support</b></a> ·
  <a href="README.ru.md"><b>Русский</b></a>
</p>

<p align="center">
  <a href="https://github.com/madonchik123/SteamInRust/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/madonchik123/SteamInRust?style=flat-square&color=4F8CFF"></a>
  <a href="https://github.com/madonchik123/SteamInRust/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/madonchik123/SteamInRust/ci.yml?branch=main&style=flat-square&label=CI"></a>
  <img alt="Windows 10 and 11, macOS 11 and later" src="https://img.shields.io/badge/Windows%2010%20%C2%B7%2011%20%C2%B7%20macOS%2011%2B-4F8CFF?style=flat-square">
  <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-2FB36B?style=flat-square">
</p>

<p align="center">
  <img src="docs/media/en/store.png" alt="A store page in SteamInRust with the Hades trailer playing" width="100%">
</p>

# SteamInRust

**The Steam desktop client, rewritten in Rust.** Store, library, downloads,
friends, chat, inventory, Market, Steam Cloud and the Shift+Tab overlay, in one
native process with no embedded browser. It signs in to your own Steam account
and talks to Steam's servers directly.

- **Fast and light:** its window is up in about two and a half seconds, and it
  idles at about 115 MB in one process. The official client is a Chromium app
  with a dozen `steamwebhelper.exe` processes; SteamInRust draws everything
  itself on the GPU with [egui](https://github.com/emilk/egui).
- **Your games, as they are:** it uses your normal Steam account and library.
  Games with anti-cheat still start through the official client, so nothing
  changes for them.
- **Windows and Mac:** Windows 10 and 11, and macOS 11 or later, where Windows
  games run through Steam Play with CrossOver or Wine.
- **Your look:** based on [Steam Redesign](https://www.figma.com/community/file/1302616100790619521/steam-redesign)
  by **Juxtopposed**. The whole look is a theme, so the old one is still there
  as **Classic**, and you can make your own.

Free, open source (MIT) and unofficial.

## Screenshots

<table>
  <tr>
    <td width="50%">
      <img src="docs/media/en/library.png" alt="The library: what's new, recent games and the games list">
      <p align="center"><sub><b>Library</b> — what's new, recent games, collections</sub></p>
    </td>
    <td width="50%">
      <img src="docs/media/en/community.png" alt="The Community home: friends' activity with screenshots and reviews">
      <p align="center"><sub><b>Community</b> — your friends' screenshots, reviews and achievements</sub></p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/media/en/profile.png" alt="A profile: level, badges, game collection and links">
      <p align="center"><sub><b>Profiles</b> — backgrounds, badges and showcases</sub></p>
    </td>
    <td width="50%">
      <img src="docs/media/en/inventory.png" alt="Inventory: a Dota 2 item with its market price and price chart">
      <p align="center"><sub><b>Inventory</b> — market prices and the price chart</sub></p>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <img src="docs/media/en/startup-race.gif" alt="SteamInRust and Steam starting side by side">
      <p align="center"><sub><b>Start-up</b> — SteamInRust and Steam starting side by side</sub></p>
    </td>
    <td width="50%">
      <img src="docs/media/en/bigpicture.gif" alt="Big Picture: the home screen and library, driven with the keyboard">
      <p align="center"><sub><b>Big Picture</b> — the TV mode, driven with the keyboard</sub></p>
    </td>
  </tr>
</table>

<sub>Screenshots from <code>--demo</code> mode, which uses sample account data, in the SteamInRust theme.</sub>

## What works today

Everything below is in the current release. Area-by-area status:
[parity](docs/parity.md).

- **Store.** Front page, search, tags with filters, wishlist and cart. Game
  pages play trailers natively. Prices are in your wallet's currency, and games
  you own are marked. You can gift a game, even one you own, and SteamInRust
  checks first whether Steam will deliver it to that friend's region. Payment
  happens on Steam's website, as Steam requires. Search suggests games as you
  type, and you can reorder your wishlist by dragging. Bundle and package
  pages, curators you can follow, and writing your own reviews. Also the
  discovery feed and the Points Shop.
- **Library.** Every game you own, collections (your Steam Favorites and Hidden
  included, and dynamic ones that fill themselves from filters), achievements
  and full Properties: launch options, language, betas, DLC, Steam Cloud, verify
  files, and moving a game to another library folder. Non-Steam games get the same
  menu and page as Steam games, and any game can have your own artwork (icon,
  cover, background, logo), like in Steam.
- **Downloads.** SteamInRust's own depot downloader. It has a queue, pause and
  resume, and downloads that survive a restart. It shows network and disk
  speed separately, and picks the fastest of Steam's download regions. On a
  Mac you pick the macOS or the Windows (Steam Play) version, each with its
  size.
- **Friends and chat.** Live status with the game and rich presence, chat with
  history and group chats, all in one Friends & Chat window like Steam's: the
  open chat sits beside your friends list. Steam emoticons and emoji with a
  picker, slash commands (`/me`, `/code`, `/spoiler`, `/random`, `/store`…),
  reactions, link cards and pictures. Voice chat: calls with friends and
  group voice channels, with push-to-talk. Manage your group chats like in
  Steam: notifications, invite links, channels, roles, bans. Right-click a
  friend to join their game or look up their server.
- **Community.** A Community home built around players: your friends'
  activity (screenshots, artwork, reviews, achievements), Explore, and news
  from the developers of your games, and you can post a status for your
  friends. Plus game hubs, Workshop pages, guides and discussions (you can
  start one), broadcasts to watch, a manager for your screenshots, and groups
  you can join, leave and answer invites to, all inside the app.
- **Profiles.** Profiles with their backgrounds (animated ones play), Steam's
  profile themes, badges, showcases and comments. Add friends from a profile.
  Edit your own profile like on Steam: avatar and frame, background, mini
  profile, theme and the full privacy settings.
- **Workshop.** Browse a game's Workshop with its own tag filters. Subscribing
  downloads the item right away, and missing or updated items download before
  the game starts, like in Steam.
- **Account.** Account details, purchase history, licenses and your Steam
  Family (invite, accept, remove, leave), as native pages.
- **Inventory, Market and trading.** Every game's inventory, market prices, order book and
  price chart. Selling uses Steam's real fees; you confirm in the Steam Mobile app.
  Buying, buy orders, gems, booster packs and pending gifts are in the app too.
  Trade offers in the app: see what each side is worth, accept, decline, counter,
  or build a new offer from both inventories with filters, sorting and prices.
- **Steam Cloud.** Sync before you play and after you quit, conflicts with
  local backups, and saves made offline upload once you're back online.
- **Games.** Games without anti-cheat get achievements, stats, cloud saves,
  lobbies, P2P, Workshop, inventory, the server browser, screenshots and Steam
  Input from SteamInRust's own `steamclient`, 32-bit games included. Older
  multiplayer games (like Human Fall Flat) play with friends and strangers on
  the official client.
  Games with VAC, Easy Anti-Cheat or BattlEye always start through the official
  client, silently, so their anti-cheat runs as intended
  ([how](docs/steam-compatibility.md)).
  On a Mac, Windows games run through Steam Play with CrossOver or Wine
  ([how to set it up](#windows-games-on-a-mac-steam-play)). You can also host a
  game server from the app.
- **Overlay.** Shift+Tab in the running game opens friends, chat,
  achievements, guides and notes. Like Steam's, it's drawn inside the game
  (D3D11 and D3D12 games), so it works in full screen, and the game gets no input while
  it's open. The controller's Guide button opens it too. You can pin any of
  them over the game, take screenshots with F12 and show an FPS counter.
- **Offline mode.** It works like Steam's. If the connection drops, SteamInRust
  reconnects without signing you out, and your running games keep going.
- **Big Picture.** A full-screen mode for the TV, driven by a controller or the
  keyboard: home, library, game pages with trailers, installing, store with an
  on-screen keyboard, downloads, friends with a full-screen chat, and the
  settings you'd change from the couch. Open it from the menu, with the
  controller's Guide button, or start with `--bigpicture`.
- **Themes.** A theme sets the whole look: colors, fonts, pictures, icons,
  how each control looks and the layout (navigation on top or on the left,
  where the friends list docks, compact or roomy). **SteamInRust** (the new
  look) and **Classic** are built in, and a theme is just a folder you can
  make yourself: [docs/themes.md](docs/themes.md).
- **Plugins.** Small [Rhai](https://rhai.rs) scripts can add pages,
  buttons on game pages and items in friends' menus. They can read your
  library, achievements, downloads, wishlist, store prices, inventory and
  trades, run timers, and make web requests to the sites they list. They get
  only the permissions you approve ([docs/plugin-api.md](docs/plugin-api.md)).
- **Seven languages**: English, Russian, Simplified Chinese, Spanish, Brazilian
  Portuguese, German and French, picked from your system language.

## Performance

**SteamInRust shows its window about 2.5 times sooner than Steam, has your
library fully drawn about twice as soon, and uses about a ninth of the
memory**, on the same PC, account and network. Measured on 19 November 2026 on
a Ryzen 5 5600 with 16 GB of RAM, Windows 11, SteamInRust 0.10.0 with the new
look against Steam 11.23.65.88. Both clients started on the library. Every
figure is the middle result of 3 runs:

| Metric | Steam | SteamInRust | Difference |
| --- | ---: | ---: | ---: |
| Start → first window | 6.3 s | **2.5 s** | **2.5× sooner** |
| Start → main window | 11.4 s | **2.4 s** | **4.8× sooner** |
| Start → library fully drawn | 19.1 s | **9.6 s** | **2× sooner** |
| Memory when idle (private bytes) | 1,016 MB | **115 MB** | **8.8× less** |
| CPU when idle | 7.7 % of a core | **0.08 %** | **96× less** |
| Processes | 8 | **1** | **7 fewer** |
| Program size | 1,084 MB | **34.8 MB** | **31× smaller** |
| Open the Store | 1.84 s | **0.81 s** | **2.3× faster** |
| Open a game page in the library | 0.75 s | **0.03 s** | **25× faster** |
| Open Friends & Chat | 1.21 s | **0.05 s** | **24× faster** |

Start times are cold starts (nothing in the file cache). Compared with the
previous run (0.7.1, before the redesign), SteamInRust uses less memory of its
own (163 → 115 MB), and its library takes longer to be fully drawn
(4.8 → 9.6 s): in this run it opened on a grid of game covers, which all
download at start-up. Method, ranges, warm starts and what was left out:
[docs/benchmarks.md](docs/benchmarks.md).

## Download

Get it from [the latest release](https://github.com/madonchik123/SteamInRust/releases/latest).
You need a Steam account: sign in with your password and Steam Guard, or scan
the QR code with the Steam Mobile app.

| File | Platform & install |
| --- | --- |
| `SteamInRust-Setup-<version>.exe` | **Windows 10 or 11 (64-bit)** — the installer. Installs for your user only, without administrator rights, into `%LOCALAPPDATA%\Programs\SteamInRust`, and updates itself. Uninstall from **Settings → Apps** |
| `SteamInRust-<version>-portable.zip` | **Windows** — the same app with no installer. Doesn't update itself |
| `SHA256SUMS.txt` | Checksums for both Windows files |
| `SteamInRust-<version>-macos.dmg` | **macOS 11 or later on Apple Silicon** (Apple Silicon and Intel games) — drag SteamInRust to Applications; it updates itself. To remove it, drag it to the Bin |
| `SHA256SUMS-macos.txt` | Checksum for the disk image |
| `SteamInRust-<version>-linux-x86_64.tar.gz` | **Linux (64-bit), preview** — unpack it and run `./install.sh` (installs for your user into `~/.local`; `./install.sh --uninstall` removes it) |
| `SteamInRust-<version>-x86_64.AppImage` | **Linux (64-bit), preview** — a single file, no install: make it executable and run it |
| `SHA256SUMS-linux.txt` | Checksums for the Linux files |

> **Note on Windows:** SmartScreen may warn about a new unsigned app. Click
> **More info → Run anyway**.

> **Note on macOS:** the app isn't signed by an Apple developer account, so the
> first time macOS says it can't check it for malicious software. Open it once
> with **right-click → Open → Open**, or allow it in **System Settings → Privacy
> & Security → Open Anyway**. New installs go to Steam's usual folder
> (`~/Library/Application Support/Steam`) unless you pick another.

> **Note on Linux (preview):** needs GTK 3 (installed on most desktops) and, for
> the tray icon on GNOME, the AppIndicator extension. It doesn't update itself:
> it tells you when a new version is out and opens the release page. Closing the
> window quits the app on Wayland (windows can't be hidden there). Not yet on
> Linux: Steam's overlay, achievements and cloud saves inside games, and
> screenshots by key.

### Windows games on Linux (Proton)

Games that only have a Windows version install and play like any other, through
[Proton](https://github.com/ValveSoftware/Proton) or Wine:

- Proton versions from your Steam library (and `compatibilitytools.d`, such as
  GE-Proton) are found on their own. They start inside the Steam Linux Runtime
  they ask for, like the official client does.
- **Settings → Compatibility → Get compatibility tools** installs Proton and its
  runtime from Steam without the Steam client. Pick the default tool there, or
  force one for a single game in **Properties → Compatibility**.
- Games with anti-cheat (VAC, Easy Anti-Cheat, BattlEye…) stay with the official
  Steam client.

### Windows games on a Mac (Steam Play)

With [CrossOver](https://www.codeweavers.com/crossover) or a free
[Wine build](https://github.com/Gcenx/macOS_Wine_builds) in Applications, games
that only have a Windows version install and play like any other: their
Windows version runs through Wine, with achievements and cloud saves through
SteamInRust.

- Pick the default tool in **Settings → Compatibility**, or force one for a
  single game in its **Properties → Compatibility** (that also gets the Windows
  version of a game that has a Mac one).
- Without CrossOver or Wine, a Windows-only game's page offers to install Wine
  for you (a free 225 MB download, checked before it's used).
- Games with anti-cheat (VAC, Easy Anti-Cheat, BattlEye…) can't run on a Mac
  and say so.

## Is it safe to use?

### Is my account safe?

SteamInRust signs in the way the official client and the Steam Mobile app do.
Your sign-in stays on your PC, in your user's app data folder, and is only sent
to Steam.

### What about anti-cheat?

SteamInRust never touches anti-cheat. Games that use it always run through
Valve's client.

### What else does it connect to?

Apart from Steam, the app only contacts GitHub (for updates) and an
exchange-rate service (when you check a gift's region). If you add your own
key, it also contacts IsThereAnyDeal (price history). There is no telemetry.

### Is it official?

No. SteamInRust isn't made or approved by Valve.

## Plugins

A plugin is a folder with a manifest and a script. This one adds a page that
counts your online friends:

```toml
# plugins/friends-online/plugin.toml
id = "friends-online"
name = "Friends online"
version = "1.0.0"
permissions = ["friends.read"]

[page]
title = "Friends online"
icon = "users"
```

```rust
// plugins/friends-online/main.rhai
fn page() {
    let online = friends().filter(|f| f.status != "Offline");
    [
        #{ type: "heading", text: "Friends online" },
        #{ type: "stat", label: "Right now", value: online.len().to_string() },
    ]
}
```

- **Sandboxed:** scripts can't reach files or other programs, only the API they
  were granted.
- **Network is opt-in:** a plugin needs `network` plus a `hosts` list in its
  manifest (https only, and never to your own computer or network), which you
  see before enabling it.
- **What they can do:** run timers, add buttons to game pages and items to
  friends' menus, launch installed games, and read your library and
  achievements. Watch and control downloads, read store pages and prices, and
  value your inventory and trade offers (accepting or sending a trade always
  asks you). On their page they draw inputs, switches, tables and images.

The API is described in [`docs/plugin-api.md`](docs/plugin-api.md), with
examples in [`crates/plugins/examples`](crates/plugins/examples) (Wishlist
Sales checks your wishlist's prices every hour and tells you about discounts;
Trade Helper tells you what a new trade offer is worth).

## Project status

**0** not started · **0.25** started · **0.5** usable, big parts missing ·
**0.75** mostly there · **1** complete. What's missing in each area:
[docs/parity.md](docs/parity.md).

| Area | Score |
| --- | ---: |
| Sign-in and accounts | 0.75 |
| Offline mode and reconnecting | 1 |
| Library | 0.75 |
| Downloads and installs | 1 |
| Store | 1 |
| Friends and chat | 0.75 |
| Community | 0.75 |
| Inventory and Market | 0.75 |
| Steam Cloud | 1 |
| Steam features inside games | 0.75 |
| Shift+Tab overlay | 0.75 |
| Notifications and tray | 1 |
| Settings, languages, updates | 0.75 |
| Big Picture | 0.75 |
| Remote Play | 0 |

## Build from source

Needs [Rust](https://rustup.rs) and [CMake](https://cmake.org) (it builds the
Opus voice codec). On Windows also MinGW-w64: the project uses the GNU
toolchain there (see `rust-toolchain.toml`).

```sh
git clone https://github.com/madonchik123/SteamInRust.git
cd SteamInRust
cargo run                   # sign in with your account
cargo run -- --demo         # sample data, no sign-in
cargo test --workspace
cargo xtask steamclient32   # the DLL for 32-bit games (needs a 32-bit MinGW)
cargo xtask package         # installer and portable zip (macOS: a .dmg, Linux: a tarball and an AppImage) in target/package/dist
```

On Linux, install the development packages first (names for Debian and Ubuntu:
`libgtk-3-dev libasound2-dev libdbus-1-dev libxdo-dev libayatana-appindicator3-dev
libxkbcommon-dev libwayland-dev libudev-dev pkg-config cmake perl make`; Fedora:
`gtk3-devel alsa-lib-devel dbus-devel libayatana-appindicator-gtk3-devel
libxdo-devel`), and set `RUSTUP_TOOLCHAIN=stable`, because `rust-toolchain.toml`
names the Windows toolchain. OpenSSL is built into the app. The AppImage needs
[`appimagetool`](https://github.com/AppImage/appimagetool) (`APPIMAGETOOL=/path`).

On macOS, install the Xcode command line tools (`xcode-select --install`), then
tell rustup to use the Mac's own toolchain in the project folder, once:

```sh
rustup override set stable
cargo xtask steamclient-mac  # the steamclient games load, for Apple and Intel games
cargo xtask steamclient-win  # Steam Play: the Windows steamclient (needs brew install mingw-w64)
```

<details>
<summary>How the code is laid out</summary>

```
apps/desktop     the app: window, sign-in, overlay, tray, updater, pages (builtin/)
apps/installer   installer, updater and uninstaller
xtask            release packaging (cargo xtask package)
crates/
  client         the engine: commands in, events out; PICS, chat, cloud, market
  net            connection to Steam: WebSocket, framing, jobs, service calls
  auth           sign-in: RSA password, QR, Steam Guard, refresh tokens
  depot          depot downloader
  steamclient    the steamclient DLL that games load
  store          store APIs: browse, reviews, tags, trailers, news
  video          trailer player: HLS; Media Foundation and WASAPI (Windows),
                 VideoToolbox and AudioToolbox (macOS)
  local          the Steam folders on disk: libraries, manifests, verify
  plugins        Rhai plugins
  extensions     the interface every page implements
  i18n           translations (locales/ru.toml)
  ui             themes (packages in ui/themes), fonts, shared controls
  proto          Steam's .proto files, compiled with protox
  vdf, model     KeyValues parser, shared types
```
</details>

## Support the project

SteamInRust is free and has no ads or telemetry. If it's useful to you, you
can support its development on [Boosty](https://boosty.to/32tq).

## Contributing

Issues and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md)
first. Pull request titles follow Conventional Commits (`feat: …`, `fix: …`),
since that's how releases and the changelog are made. Areas that still need
work are in [docs/parity.md](docs/parity.md).

## Credits

- **Design:** [Steam Redesign](https://www.figma.com/community/file/1302616100790619521/steam-redesign)
  by **Juxtopposed**, shared on Figma Community
  ([the video about it](https://youtu.be/cDY2p1CTkPo)). SteamInRust's default
  theme follows it; the code, the theme system and any mistakes in the port are
  ours.
- **Fonts:** [Inter](https://rsms.me/inter/) (OFL). **Icons:**
  [Phosphor](https://phosphoricons.com) (MIT).
- **Protocol definitions:** [SteamDatabase/Protobufs](https://github.com/SteamDatabase/Protobufs).
- **Price history:** [IsThereAnyDeal](https://isthereanydeal.com).

## License

[MIT](LICENSE). Steam is a trademark of Valve Corporation. SteamInRust is not
affiliated with, endorsed or sponsored by Valve.
