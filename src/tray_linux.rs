//! StatusNotifierItem tray (KDE natively; GNOME needs the AppIndicator extension).

use crate::{Status, autostart, combo_labels, i18n, icon, poll_loop};
use ksni::blocking::TrayMethods;
use ksni::menu::{CheckmarkItem, StandardItem, SubMenu};
use ksni::{Category, Icon, MenuItem, ToolTip};
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

struct G435Tray {
    status: Status,
    refresh: Sender<()>,
}

fn pixmap(size: usize, percent: Option<u8>) -> Icon {
    // SNI wants ARGB32 in network byte order.
    let data = icon::render(size, percent)
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[3], p[0], p[1], p[2]])
        .collect();
    Icon {
        width: size as i32,
        height: size as i32,
        data,
    }
}

impl ksni::Tray for G435Tray {
    fn id(&self) -> String {
        "g435-tray".into()
    }

    fn title(&self) -> String {
        self.status.text()
    }

    fn category(&self) -> Category {
        Category::Hardware
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let p = self.status.percent();
        vec![pixmap(32, p), pixmap(64, p)]
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: "Logitech G435".into(),
            description: self.status.text(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: self.status.text(),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            SubMenu {
                label: i18n::headset_buttons().into(),
                icon_name: "audio-headset".into(),
                submenu: combo_labels()
                    .map(|label| {
                        StandardItem {
                            label,
                            enabled: false,
                            ..Default::default()
                        }
                        .into()
                    })
                    .collect(),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: i18n::refresh_now().into(),
                icon_name: "view-refresh".into(),
                activate: Box::new(|t: &mut Self| {
                    t.status = Status::Pending;
                    let _ = t.refresh.send(());
                }),
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: i18n::start_at_login().into(),
                checked: autostart::is_enabled(),
                activate: Box::new(|_: &mut Self| {
                    if let Err(e) = autostart::set_enabled(!autostart::is_enabled()) {
                        eprintln!("g435-tray: {}: {e}", i18n::autostart_failed());
                    }
                }),
                ..Default::default()
            }
            .into(),
            SubMenu {
                label: i18n::language().into(),
                submenu: vec![
                    CheckmarkItem {
                        label: i18n::italian().into(),
                        checked: i18n::get() == i18n::Lang::It,
                        activate: Box::new(|_: &mut Self| i18n::set(i18n::Lang::It)),
                        ..Default::default()
                    }
                    .into(),
                    CheckmarkItem {
                        label: i18n::english().into(),
                        checked: i18n::get() == i18n::Lang::En,
                        activate: Box::new(|_: &mut Self| i18n::set(i18n::Lang::En)),
                        ..Default::default()
                    }
                    .into(),
                ],
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: i18n::quit().into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|_: &mut Self| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn run(interval: Duration) {
    // Re-checked periodically: the control goes back to 100% when the dongle
    // is plugged in again.
    std::thread::spawn(|| {
        loop {
            crate::audio::unblock_volume_up();
            std::thread::sleep(Duration::from_secs(5));
        }
    });

    let (refresh_tx, refresh_rx) = mpsc::channel();
    let tray = G435Tray {
        status: Status::Pending,
        refresh: refresh_tx,
    };
    let handle = match tray.spawn() {
        Ok(h) => h,
        Err(e) => crate::fail(&format!("{}: {e}", i18n::tray_failed())),
    };
    poll_loop(refresh_rx, interval, |status| {
        handle.update(|t| t.status = status);
    });
}
