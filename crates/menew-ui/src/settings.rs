//! The settings window (`menew settings`, the palette and the tray). The Mac has its own Settings view;
//! here it is a libadwaita preferences window over `~/.config/menew/config.json`, so nobody has to edit
//! JSON by hand. Everything is saved the moment it changes. Two things are read by the daemon when it
//! starts (the interface language and the clipboard service), so the window says so instead of pretending
//! the change already happened.

use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use menew_core::strings::tr;
use menew_core::{autostart, current_language, Config, Language};
use std::cell::RefCell;
use std::rc::Rc;
use tracing::{info, warn};

/// What the window asks of the daemon for the rows that are not a plain `config.json` key.
pub struct SettingsHooks {
    /// "Welcome and setup": the setup window of the first start.
    pub show_welcome: Rc<dyn Fn()>,
    /// "Check for updates now".
    pub check_updates: Rc<dyn Fn()>,
    /// Turn the automatic update check on or off; the daemon's updater owns that state.
    pub set_auto_update: Rc<dyn Fn(bool)>,
}

pub struct SettingsWindow {
    window: adw::PreferencesWindow,
    config: Rc<RefCell<Config>>,
}

/// The name of a language in that language (never translated).
fn language_name(lang: Language) -> &'static str {
    match lang {
        Language::En => "English",
        Language::Pt => "Português",
        Language::De => "Deutsch",
        Language::Es => "Español",
        Language::Zh => "中文",
    }
}

fn language_index(lang: Language) -> u32 {
    Language::ALL.iter().position(|l| *l == lang).map(|i| i as u32 + 1).unwrap_or(0)
}

fn toast(window: &adw::PreferencesWindow, text: &str) {
    window.add_toast(adw::Toast::new(text));
}

pub(super) fn save(window: &adw::PreferencesWindow, config: &Rc<RefCell<Config>>, lang: Language) {
    match config.borrow().save() {
        Ok(()) => toast(window, &tr("settings_saved", lang, &[])),
        Err(e) => {
            warn!("Settings: could not write config.json: {}", e);
            toast(window, &format!("config.json: {e}"));
        }
    }
}

fn action_row(title: &str, subtitle: &str) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(title).subtitle(subtitle).activatable(true).build();
    row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));
    row
}

fn switch_row(title: &str, subtitle: &str, active: bool) -> adw::SwitchRow {
    adw::SwitchRow::builder().title(title).subtitle(subtitle).active(active).build()
}

impl SettingsWindow {
    pub fn new(app: &adw::Application, hooks: SettingsHooks) -> Rc<Self> {
        let lang = current_language();
        let config = Rc::new(RefCell::new(Config::load()));
        let window = adw::PreferencesWindow::builder()
            .application(app)
            .search_enabled(false)
            .build();
        window.set_title(Some(&tr("settings_title", lang, &[])));
        window.set_hide_on_close(true);
        window.set_default_size(640, 720);

        // ---- General: language, start at login, welcome, updates ----
        let general = adw::PreferencesPage::new();
        general.set_title(&tr("settings_general", lang, &[]));
        let group = adw::PreferencesGroup::new();

        let mut names = vec![tr("settings_language_system", lang, &[])];
        names.extend(Language::ALL.iter().map(|l| language_name(*l).to_string()));
        let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let model = gtk4::StringList::new(&name_refs);
        let combo = adw::ComboRow::builder().title(tr("settings_language", lang, &[])).model(&model).build();
        combo.set_subtitle(&tr("settings_language_hint", lang, &[]));
        let chosen = config.borrow().language.as_deref().map(Language::from_code).map(language_index).unwrap_or(0);
        combo.set_selected(chosen);
        {
            let config = Rc::clone(&config);
            let window = window.clone();
            combo.connect_selected_notify(move |row| {
                let selected = row.selected();
                let want = if selected == 0 {
                    None
                } else {
                    Language::ALL.get(selected as usize - 1).map(|l| l.code().to_string())
                };
                if config.borrow().language == want {
                    return;
                }
                config.borrow_mut().language = want.clone();
                // most of the interface is built when the daemon starts: the change is applied then
                let lang = want.as_deref().map(Language::from_code).unwrap_or_else(Language::detect);
                info!("Settings: language set to {:?} for the next start", lang);
                save(&window, &config, current_language());
            });
        }
        group.add(&combo);

        let login = switch_row(
            &tr("settings_autostart", lang, &[]),
            &tr("settings_autostart_sub", lang, &[]),
            autostart::is_enabled(),
        );
        {
            login.connect_active_notify(move |row| {
                let want = row.is_active();
                if autostart::is_enabled() == want {
                    return;
                }
                match autostart::set_enabled(want) {
                    Ok(()) => info!("Settings: start at login set to {}", want),
                    Err(e) => {
                        warn!("Settings: could not change start at login: {}", e);
                        // put the switch back where the desktop really is
                        row.set_active(!want);
                    }
                }
            });
        }
        group.add(&login);
        general.add(&group);

        let actions = adw::PreferencesGroup::new();
        let welcome = action_row(&tr("act_welcome", lang, &[]), &tr("settings_welcome_sub", lang, &[]));
        {
            let hook = Rc::clone(&hooks.show_welcome);
            let window = window.clone();
            welcome.connect_activated(move |_| {
                window.set_visible(false);
                hook();
            });
        }
        actions.add(&welcome);
        let check = action_row(&tr("settings_check_now", lang, &[]), &tr("settings_auto_update_sub", lang, &[]));
        {
            let hook = Rc::clone(&hooks.check_updates);
            check.connect_activated(move |_| hook());
        }
        actions.add(&check);
        general.add(&actions);
        crate::settings_editors::add_controls(&window, &general, &config, lang);
        window.add(&general);
        crate::settings_editors::add_world_clocks(&window, &config, lang);
        crate::settings_editors::add_quick_links(&window, &config, lang);

        // ---- Clipboard ----
        let clipboard = adw::PreferencesPage::new();
        clipboard.set_title(&tr("settings_clipboard", lang, &[]));
        let clip_group = adw::PreferencesGroup::new();

        let modes = gtk4::StringList::new(&[
            &tr("settings_paste_auto", lang, &[]),
            &tr("settings_paste_copy", lang, &[]),
        ]);
        let paste = adw::ComboRow::builder().title(tr("settings_paste_mode", lang, &[])).model(&modes).build();
        paste.set_subtitle(&tr("settings_paste_sub", lang, &[]));
        paste.set_selected(if config.borrow().paste_mode == menew_core::config::PasteMode::CopyOnly { 1 } else { 0 });
        {
            let config = Rc::clone(&config);
            let window = window.clone();
            paste.connect_selected_notify(move |row| {
                let want = if row.selected() == 1 {
                    menew_core::config::PasteMode::CopyOnly
                } else {
                    menew_core::config::PasteMode::Auto
                };
                if config.borrow().paste_mode == want {
                    return;
                }
                config.borrow_mut().paste_mode = want;
                save(&window, &config, current_language());
            });
        }
        clip_group.add(&paste);

        let max = adw::SpinRow::builder()
            .title(tr("settings_max_items", lang, &[]))
            .subtitle(tr("settings_max_items_sub", lang, &[]))
            .adjustment(&gtk4::Adjustment::new(config.borrow().clipboard_max_items as f64, 20.0, 5000.0, 10.0, 100.0, 0.0))
            .climb_rate(10.0)
            .build();
        {
            let config = Rc::clone(&config);
            let window = window.clone();
            max.connect_value_notify(move |row| {
                let want = row.value().round().max(20.0) as usize;
                if config.borrow().clipboard_max_items == want {
                    return;
                }
                config.borrow_mut().clipboard_max_items = want;
                save(&window, &config, current_language());
            });
        }
        clip_group.add(&max);

        let days = adw::SpinRow::builder()
            .title(tr("settings_auto_delete", lang, &[]))
            .subtitle(tr("settings_auto_delete_sub", lang, &[]))
            .adjustment(&gtk4::Adjustment::new(config.borrow().clipboard_auto_delete_days as f64, 0.0, 365.0, 1.0, 10.0, 0.0))
            .climb_rate(1.0)
            .build();
        {
            let config = Rc::clone(&config);
            let window = window.clone();
            days.connect_value_notify(move |row| {
                let want = row.value().round().max(0.0) as u32;
                if config.borrow().clipboard_auto_delete_days == want {
                    return;
                }
                config.borrow_mut().clipboard_auto_delete_days = want;
                save(&window, &config, current_language());
            });
        }
        clip_group.add(&days);

        let ocr = switch_row(&tr("settings_ocr", lang, &[]), &tr("settings_ocr_sub", lang, &[]), config.borrow().clipboard_ocr);
        {
            let config = Rc::clone(&config);
            let window = window.clone();
            ocr.connect_active_notify(move |row| {
                let want = row.is_active();
                if config.borrow().clipboard_ocr == want {
                    return;
                }
                config.borrow_mut().clipboard_ocr = want;
                save(&window, &config, current_language());
            });
        }
        clip_group.add(&ocr);

        let ignored = adw::EntryRow::builder()
            .title(tr("settings_ignored_apps", lang, &[]))
            .text(config.borrow().clipboard_ignored_apps.join(", "))
            .build();
        ignored.set_tooltip_text(Some(&tr("settings_ignored_apps_sub", lang, &[])));
        {
            let config = Rc::clone(&config);
            let window = window.clone();
            ignored.connect_changed(move |row| {
                let want: Vec<String> = row
                    .text()
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if config.borrow().clipboard_ignored_apps == want {
                    return;
                }
                config.borrow_mut().clipboard_ignored_apps = want;
                save(&window, &config, current_language());
            });
        }
        clip_group.add(&ignored);
        clipboard.add(&clip_group);
        window.add(&clipboard);

        // ---- Updates ----
        let updates = adw::PreferencesPage::new();
        updates.set_title(&tr("settings_updates", lang, &[]));
        let upd_group = adw::PreferencesGroup::new();
        let auto = switch_row(
            &tr("settings_auto_update", lang, &[]),
            &tr("settings_auto_update_sub", lang, &[]),
            config.borrow().auto_update_check,
        );
        {
            let config = Rc::clone(&config);
            let window = window.clone();
            let hook = Rc::clone(&hooks.set_auto_update);
            auto.connect_active_notify(move |row| {
                let want = row.is_active();
                if config.borrow().auto_update_check == want {
                    return;
                }
                config.borrow_mut().auto_update_check = want;
                hook(want);
                save(&window, &config, current_language());
            });
        }
        upd_group.add(&auto);
        updates.add(&upd_group);
        window.add(&updates);

        // ---- Tray metrics ----
        let tray = adw::PreferencesPage::new();
        tray.set_title(&tr("settings_tray", lang, &[]));
        let tray_group = adw::PreferencesGroup::new();
        tray_group.set_title(&tr("settings_tray_metrics", lang, &[]));
        tray_group.set_description(Some(&tr("settings_tray_sub", lang, &[])));
        let metrics = [
            ("cpu", "metric_cpu"),
            ("cpuGraph", "metric_cpu_graph"),
            ("ram", "metric_ram"),
            ("net", "metric_net"),
            ("disk", "metric_disk"),
            ("battery", "metric_battery"),
        ];
        for (id, key) in metrics {
            let row = switch_row(&tr(key, lang, &[]), "", config.borrow().monitor_tray_items.iter().any(|m| m == id));
            {
                let config = Rc::clone(&config);
                let window = window.clone();
                row.connect_active_notify(move |row| {
                    let want = row.is_active();
                    let mut items = config.borrow().monitor_tray_items.clone();
                    let has = items.iter().any(|m| m == id);
                    if has == want {
                        return;
                    }
                    if want {
                        items.push(id.to_string());
                    } else {
                        items.retain(|m| m != id);
                    }
                    config.borrow_mut().monitor_tray_items = items;
                    save(&window, &config, current_language());
                });
            }
            tray_group.add(&row);
        }
        tray.add(&tray_group);
        window.add(&tray);

        // ---- About ----
        let about = adw::PreferencesPage::new();
        about.set_title(&tr("settings_about", lang, &[]));
        let about_group = adw::PreferencesGroup::new();
        about_group.add(&adw::ActionRow::builder().title("Menew").subtitle(tr("settings_version", lang, &[env!("CARGO_PKG_VERSION")])).build());
        let site = action_row(&tr("settings_website", lang, &[]), "menew.pururucos.com.br");
        site.connect_activated(|_| {
            let _ = gtk4::gio::AppInfo::launch_default_for_uri("https://menew.pururucos.com.br/linux", gtk4::gio::AppLaunchContext::NONE);
        });
        about_group.add(&site);
        about.add(&about_group);
        window.add(&about);

        Rc::new(Self { window, config })
    }

    pub fn show(&self) {
        self.window.present();
        info!("Settings window presented");
    }

    /// The config as it is now (tests).
    pub fn config(&self) -> Config {
        self.config.borrow().clone()
    }
}
