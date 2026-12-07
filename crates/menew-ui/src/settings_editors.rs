use libadwaita as adw;
use libadwaita::prelude::*;
use menew_core::{Config, Language};
use menew_core::strings::tr;
use std::cell::RefCell;
use std::rc::Rc;

pub(super) fn add_controls(window: &adw::PreferencesWindow, page: &adw::PreferencesPage, config: &Rc<RefCell<Config>>, lang: Language) {
    let group = adw::PreferencesGroup::new();
    group.set_title(&tr("edit_modules", lang, &[]));
    group.set_description(Some(&tr("settings_language_hint", lang, &[])));
    for (id, key) in [("clipboard", "settings_clipboard"), ("actions", "edit_actions"), ("notes", "edit_notes")] {
        let active = match id { "clipboard" => config.borrow().modules.clipboard, "actions" => config.borrow().modules.actions, _ => config.borrow().modules.notes };
        let row = adw::SwitchRow::builder().title(tr(key, lang, &[])).active(active).build();
        let config = Rc::clone(config);
        let window = window.clone();
        row.connect_active_notify(move |row| {
            let active = row.is_active();
            match id { "clipboard" => config.borrow_mut().modules.clipboard = active, "actions" => config.borrow_mut().modules.actions = active, _ => config.borrow_mut().modules.notes = active }
            super::settings::save(&window, &config, lang);
        });
        group.add(&row);
    }
    page.add(&group);
    let group = adw::PreferencesGroup::new();
    group.set_title(&tr("edit_shortcuts", lang, &[]));
    group.set_description(Some(&tr("settings_language_hint", lang, &[])));
    for (id, key) in [
        ("toggle_palette", "sc_palette"), ("toggle_clipboard", "sc_clipboard"),
        ("paste_next", "sc_paste_next"), ("capture", "shortcut_capture_desc"),
        ("capture_text", "sc_capture_text"), ("mute_mic", "sc_mute_mic"),
        ("snap_left", "sc_snap_left"), ("snap_right", "sc_snap_right"),
        ("snap_top", "sc_snap_top"), ("snap_bottom", "sc_snap_bottom"),
        ("snap_max", "sc_snap_max"), ("new_note", "sc_new_note"),
    ] {
        let active = !config.borrow().disabled_shortcuts.iter().any(|s| s == id);
        let row = adw::SwitchRow::builder().title(tr(key, lang, &[])).active(active).build();
        let config = Rc::clone(config);
        let window = window.clone();
        row.connect_active_notify(move |row| {
            let mut cfg = config.borrow_mut();
            cfg.disabled_shortcuts.retain(|s| s != id);
            if !row.is_active() { cfg.disabled_shortcuts.push(id.to_string()); }
            drop(cfg);
            super::settings::save(&window, &config, lang);
        });
        group.add(&row);
    }
    page.add(&group);
}


fn clear_list(list: &gtk4::ListBox) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

fn render_clocks(list: &gtk4::ListBox, window: &adw::PreferencesWindow, config: &Rc<RefCell<Config>>, lang: Language) {
    use menew_core::time_zones::{self, TzCtx, Zone};
    clear_list(list);
    let clocks = config.borrow().world_clocks.clone();
    let ctx = TzCtx::system();
    for (index, id) in clocks.iter().enumerate() {
        let zone = Zone::Named(id.clone());
        let row = adw::ActionRow::builder()
            .title(time_zones::city(&zone, lang))
            .subtitle(format!("{}  {}", id, time_zones::time(&ctx, ctx.now, &zone, lang)))
            .build();
        for (icon, label, operation) in [
            ("go-up-symbolic", "edit_move_up", 0),
            ("go-down-symbolic", "edit_move_down", 1),
            ("user-trash-symbolic", "edit_remove", 2),
        ] {
            let button = gtk4::Button::from_icon_name(icon);
            button.set_valign(gtk4::Align::Center);
            button.set_tooltip_text(Some(&tr(label, lang, &[])));
            button.set_sensitive(match operation { 0 => index > 0, 1 => index + 1 < clocks.len(), _ => true });
            let list = list.clone();
            let window = window.clone();
            let config = Rc::clone(config);
            button.connect_clicked(move |_| {
                let mut cfg = config.borrow_mut();
                if operation == 2 { cfg.world_clocks.remove(index); }
                else { time_zones::move_world_clock(&mut cfg.world_clocks, index, operation == 0); }
                drop(cfg);
                super::settings::save(&window, &config, lang);
                render_clocks(&list, &window, &config, lang);
            });
            row.add_suffix(&button);
        }
        list.append(&row);
    }
}

pub(super) fn add_world_clocks(window: &adw::PreferencesWindow, config: &Rc<RefCell<Config>>, lang: Language) {
    use menew_core::time_zones::{self, TzCtx, Zone};
    let page = adw::PreferencesPage::new();
    page.set_title(&tr("edit_world_clocks", lang, &[]));
    let group = adw::PreferencesGroup::new();
    group.set_description(Some(&tr("settings_language_hint", lang, &[])));
    let list = gtk4::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk4::SelectionMode::None);
    group.add(&list);
    render_clocks(&list, window, config, lang);
    let search = adw::EntryRow::builder().title(tr("edit_city_search", lang, &[])).build();
    group.add(&search);
    let results = gtk4::ListBox::new();
    results.add_css_class("boxed-list");
    results.set_selection_mode(gtk4::SelectionMode::None);
    group.add(&results);
    {
        let results = results.clone();
        let window = window.clone();
        let config = Rc::clone(config);
        search.connect_changed(move |entry| {
            clear_list(&results);
            let ctx = TzCtx::system();
            for zone in time_zones::search(&entry.text()) {
                let Zone::Named(id) = &zone else { continue };
                let row = adw::ActionRow::builder().title(time_zones::city(&zone, lang))
                    .subtitle(format!("{}  {}", id, time_zones::time(&ctx, ctx.now, &zone, lang))).build();
                let button = gtk4::Button::from_icon_name("list-add-symbolic");
                button.set_valign(gtk4::Align::Center);
                button.set_tooltip_text(Some(&tr("edit_add", lang, &[])));
                let id = id.clone();
                let list = list.clone();
                let window = window.clone();
                let config = Rc::clone(&config);
                button.connect_clicked(move |_| {
                    let added = time_zones::add_world_clock(&mut config.borrow_mut().world_clocks, &id);
                    if added {
                        super::settings::save(&window, &config, lang);
                        render_clocks(&list, &window, &config, lang);
                    }
                });
                row.add_suffix(&button);
                results.append(&row);
            }
        });
    }
    page.add(&group);
    window.add(&page);
}


fn render_links(list: &gtk4::ListBox, window: &adw::PreferencesWindow, config: &Rc<RefCell<Config>>, lang: Language) {
    use menew_core::quick_links::{self, QuickLink};
    clear_list(list);
    let links = config.borrow().quick_links.clone().unwrap_or_else(quick_links::defaults);
    for index in 0..=links.len() {
        let link = links.get(index);
        let row = adw::ExpanderRow::builder().title(link.map(|l| l.name.as_str()).unwrap_or(&tr("edit_add", lang, &[])))
            .subtitle(link.map(|l| l.keyword.as_str()).unwrap_or("")).build();
        let keyword = adw::EntryRow::builder().title(tr("edit_keyword", lang, &[])).text(link.map(|l| l.keyword.as_str()).unwrap_or("")).build();
        let name = adw::EntryRow::builder().title(tr("edit_name", lang, &[])).text(link.map(|l| l.name.as_str()).unwrap_or("")).build();
        // Set the literal title directly: the translator interprets braces as placeholders.
        let url = adw::EntryRow::builder().title(menew_core::strings::lookup("edit_url", lang).unwrap_or("URL"))
            .text(link.map(|l| l.url.as_str()).unwrap_or("")).build();
        row.add_row(&keyword);
        row.add_row(&name);
        row.add_row(&url);
        let actions = adw::ActionRow::new();
        let save = gtk4::Button::with_label(&tr("edit_save", lang, &[]));
        save.set_valign(gtk4::Align::Center);
        {
            let window = window.clone();
            let config = Rc::clone(config);
            let list = list.clone();
            save.connect_clicked(move |_| {
                if let Some(link) = QuickLink::from_settings(&keyword.text(), &name.text(), &url.text()) {
                    let mut cfg = config.borrow_mut();
                    let links = cfg.quick_links.get_or_insert_with(quick_links::defaults);
                    if index < links.len() { links[index] = link; } else { links.push(link); }
                    drop(cfg);
                    super::settings::save(&window, &config, lang);
                    render_links(&list, &window, &config, lang);
                } else {
                    window.add_toast(adw::Toast::new(&tr("edit_link_invalid", lang, &[])));
                }
            });
        }
        actions.add_suffix(&save);
        if link.is_some() {
            let remove = gtk4::Button::with_label(&tr("edit_remove", lang, &[]));
            remove.set_valign(gtk4::Align::Center);
            let window = window.clone();
            let config = Rc::clone(config);
            let list = list.clone();
            remove.connect_clicked(move |_| {
                config.borrow_mut().quick_links.get_or_insert_with(quick_links::defaults).remove(index);
                super::settings::save(&window, &config, lang);
                render_links(&list, &window, &config, lang);
            });
            actions.add_suffix(&remove);
        }
        row.add_row(&actions);
        list.append(&row);
    }
}

pub(super) fn add_quick_links(window: &adw::PreferencesWindow, config: &Rc<RefCell<Config>>, lang: Language) {
    let page = adw::PreferencesPage::new();
    page.set_title(&tr("edit_quick_links", lang, &[]));
    let group = adw::PreferencesGroup::new();
    group.set_description(Some(&tr("settings_language_hint", lang, &[])));
    let list = gtk4::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk4::SelectionMode::None);
    group.add(&list);
    render_links(&list, window, config, lang);
    let restore = adw::ActionRow::builder().title(tr("edit_restore", lang, &[])).activatable(true).build();
    {
        let config = Rc::clone(config);
        let window = window.clone();
        restore.connect_activated(move |_| {
            config.borrow_mut().quick_links = None;
            super::settings::save(&window, &config, lang);
            render_links(&list, &window, &config, lang);
        });
    }
    group.add(&restore);
    page.add(&group);
    window.add(&page);
}
