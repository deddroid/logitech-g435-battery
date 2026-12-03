//! Notification-area icon via `tray-icon`, driven by a plain Win32 message loop.

use crate::{Status, autostart, combo_labels, i18n, icon, poll_loop};
use std::sync::mpsc;
use std::time::Duration;
use std::{mem, ptr, thread};
use tray_icon::menu::{
    CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
};
use tray_icon::{Icon, TrayIconBuilder};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, SetTimer, TranslateMessage,
};

fn make_icon(percent: Option<u8>) -> Icon {
    Icon::from_rgba(icon::render(32, percent), 32, 32).expect("valid icon size")
}

pub fn run(interval: Duration) {
    let (refresh_tx, refresh_rx) = mpsc::channel();
    let (status_tx, status_rx) = mpsc::channel::<Status>();
    thread::spawn(move || {
        poll_loop(refresh_rx, interval, |s| {
            let _ = status_tx.send(s);
        })
    });

    let info = MenuItem::new(Status::Pending.text(), false, None);
    let refresh = MenuItem::new(i18n::refresh_now(), true, None);
    let startup = CheckMenuItem::new(i18n::start_at_login(), true, autostart::is_enabled(), None);
    let lang_it = CheckMenuItem::new(i18n::italian(), true, i18n::get() == i18n::Lang::It, None);
    let lang_en = CheckMenuItem::new(i18n::english(), true, i18n::get() == i18n::Lang::En, None);
    let lang_menu = Submenu::with_items(
        i18n::language(),
        true,
        &[&lang_it as &dyn IsMenuItem, &lang_en as &dyn IsMenuItem],
    )
    .expect("menu");
    let quit = MenuItem::new(i18n::quit(), true, None);
    let combos: Vec<MenuItem> = combo_labels()
        .map(|label| MenuItem::new(label, false, None))
        .collect();
    let combo_refs: Vec<&dyn IsMenuItem> = combos.iter().map(|i| i as &dyn IsMenuItem).collect();
    let combos_menu =
        Submenu::with_items(i18n::headset_buttons(), true, &combo_refs).expect("menu");
    let menu = Menu::new();
    menu.append_items(&[
        &info,
        &PredefinedMenuItem::separator(),
        &combos_menu,
        &PredefinedMenuItem::separator(),
        &refresh,
        &startup,
        &lang_menu,
        &PredefinedMenuItem::separator(),
        &quit,
    ])
    .expect("menu");

    let tray = match TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(Status::Pending.text())
        .with_icon(make_icon(None))
        .build()
    {
        Ok(t) => t,
        Err(e) => crate::fail(&format!("{}: {e}", i18n::tray_failed())),
    };

    // A thread timer wakes the loop regularly to pick up poller and menu events.
    unsafe { SetTimer(ptr::null_mut(), 0, 250, None) };
    let mut msg: MSG = unsafe { mem::zeroed() };
    let mut status = Status::Pending;
    while unsafe { GetMessageW(&mut msg, ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        while let Ok(next) = status_rx.try_recv() {
            status = next;
            let _ = tray.set_icon(Some(make_icon(status.percent())));
            let _ = tray.set_tooltip(Some(status.text()));
            info.set_text(status.text());
        }

        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == *refresh.id() {
                let _ = refresh_tx.send(());
            } else if event.id == *startup.id() {
                if autostart::set_enabled(startup.is_checked()).is_err() {
                    startup.set_checked(autostart::is_enabled());
                }
            } else if event.id == *lang_it.id() {
                i18n::set(i18n::Lang::It);
                apply_language(
                    &tray,
                    &status,
                    &info,
                    &combos_menu,
                    &combos,
                    &refresh,
                    &startup,
                    &lang_menu,
                    &lang_it,
                    &lang_en,
                    &quit,
                );
            } else if event.id == *lang_en.id() {
                i18n::set(i18n::Lang::En);
                apply_language(
                    &tray,
                    &status,
                    &info,
                    &combos_menu,
                    &combos,
                    &refresh,
                    &startup,
                    &lang_menu,
                    &lang_it,
                    &lang_en,
                    &quit,
                );
            } else if event.id == *quit.id() {
                return;
            }
        }
    }
}

fn apply_language(
    tray: &tray_icon::TrayIcon,
    status: &Status,
    info: &MenuItem,
    combos_menu: &Submenu,
    combos: &[MenuItem],
    refresh: &MenuItem,
    startup: &CheckMenuItem,
    lang_menu: &Submenu,
    lang_it: &CheckMenuItem,
    lang_en: &CheckMenuItem,
    quit: &MenuItem,
) {
    let _ = tray.set_tooltip(Some(status.text()));
    info.set_text(status.text());
    combos_menu.set_text(i18n::headset_buttons());
    for (item, label) in combos.iter().zip(combo_labels()) {
        item.set_text(label);
    }
    refresh.set_text(i18n::refresh_now());
    startup.set_text(i18n::start_at_login());
    lang_menu.set_text(i18n::language());
    lang_it.set_checked(i18n::get() == i18n::Lang::It);
    lang_en.set_checked(i18n::get() == i18n::Lang::En);
    quit.set_text(i18n::quit());
}
