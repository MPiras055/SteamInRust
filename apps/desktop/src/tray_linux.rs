//! Linux tray icon. The icon lives in a thread of its own running GTK's main
//! loop (the tray library needs one, and eframe's window loop isn't it). Linux
//! trays don't report clicks, so the icon gets a plain menu instead of the
//! app-styled window the other systems open.

use crate::tray::TrayCmd;
use i18n::t;
use model::PersonaState;
use std::sync::mpsc;
use std::time::Duration;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIconBuilder};

/// Sends a new picture to the tray thread.
pub struct Handle(mpsc::Sender<Icon>);

impl Handle {
    pub fn set_icon(&self, icon: Icon) -> bool {
        self.0.send(icon).is_ok()
    }
}

pub fn spawn(icon: Icon, tx: mpsc::Sender<TrayCmd>, ctx: egui::Context) -> Handle {
    let (icon_tx, icon_rx) = mpsc::channel::<Icon>();
    let spawned = std::thread::Builder::new().name("tray".into()).spawn(move || run(icon, icon_rx, tx, ctx));
    if let Err(e) = spawned {
        tracing::warn!("tray icon unavailable: {e}");
    }
    Handle(icon_tx)
}

fn run(icon: Icon, icons: mpsc::Receiver<Icon>, tx: mpsc::Sender<TrayCmd>, ctx: egui::Context) {
    if let Err(e) = gtk::init() {
        tracing::warn!("tray icon unavailable: {e}");
        return;
    }
    let item = |text: String, cmd: TrayCmd| (MenuItem::new(text, true, None), cmd);
    let mut entries = vec![item(t!("Show SteamInRust").to_string(), TrayCmd::Show)];
    let pages = [("Store", "store"), ("Library", "library"), ("Community", "community"), ("Profile", "profile"), ("Downloads", "downloads"), ("Settings", "settings")];
    let mut page_items = Vec::new();
    for (label, page) in pages {
        page_items.push(item(i18n::tr_dyn(label).to_string(), TrayCmd::Page(page)));
    }
    page_items.insert(3, item(t!("Friends").to_string(), TrayCmd::Friends));
    let menu = Menu::new();
    let status = Submenu::new(t!("Status").to_string(), true);
    let mut status_items = Vec::new();
    for s in [PersonaState::Online, PersonaState::Away, PersonaState::Busy, PersonaState::Invisible] {
        status_items.push(item(i18n::tr_dyn(s.label()).to_string(), TrayCmd::Status(s)));
    }
    let exit = item(t!("Exit SteamInRust").to_string(), TrayCmd::Exit);
    let _ = menu.append(&entries[0].0);
    let _ = menu.append(&PredefinedMenuItem::separator());
    for (i, _) in &page_items {
        let _ = menu.append(i);
    }
    let _ = menu.append(&PredefinedMenuItem::separator());
    for (i, _) in &status_items {
        let _ = status.append(i);
    }
    let _ = menu.append(&status);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&exit.0);
    entries.extend(page_items);
    entries.extend(status_items);
    entries.push(exit);
    let by_id: Vec<_> = entries.iter().map(|(i, c)| (i.id().clone(), *c)).collect();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if let Some((_, cmd)) = by_id.iter().find(|(id, _)| *id == e.id) {
            let _ = tx.send(*cmd);
            ctx.request_repaint();
        }
    }));
    let tray = match TrayIconBuilder::new().with_tooltip("SteamInRust").with_icon(icon).with_menu(Box::new(menu)).build() {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!("tray icon unavailable: {e}");
            return;
        }
    };
    gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
        while let Ok(icon) = icons.try_recv() {
            let _ = tray.set_icon(Some(icon));
        }
        gtk::glib::ControlFlow::Continue
    });
    gtk::main();
}
