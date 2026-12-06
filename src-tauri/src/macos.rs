// TrguiNG - next gen remote GUI for transmission torrent daemon
// Copyright (C) 2023  qu1ck (mail at qu1ck.org)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published
// by the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use crate::{i18n, tray};

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    AppHandle, Emitter, Manager,
};

/// Menu item id of the custom quit item, which saves the window state before exiting.
pub const QUIT_MENU_ID: &str = "appquit";
/// Menu item id of "File > Add Torrent File…".
pub const ADD_TORRENT_MENU_ID: &str = "addtorrent";
/// Event the main window listens for to open the "add torrent" dialog.
const ADD_TORRENT_EVENT: &str = "menu-add-torrent";

pub fn make_menu<R>(app: &AppHandle<R>) -> tauri::Result<Menu<R>>
where
    R: tauri::Runtime,
{
    let app_name = app.config().product_name.as_ref().unwrap();
    // Native menu texts are plain lookups, so placeholders are replaced here.
    let text_with_app_name = |key: &str| i18n::text(app, key).replace("{{app}}", app_name);

    Menu::with_items(app, &[
        &Submenu::with_items(app, app_name.as_str(), true, &[
            &PredefinedMenuItem::about(app, Some(text_with_app_name("native.about").as_str()), None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, Some(i18n::text(app, "native.services").as_str()))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some(text_with_app_name("native.hideApp").as_str()))?,
            &PredefinedMenuItem::hide_others(app, Some(i18n::text(app, "native.hideOthers").as_str()))?,
            &PredefinedMenuItem::show_all(app, Some(i18n::text(app, "native.showAll").as_str()))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, QUIT_MENU_ID, i18n::text(app, "native.quit"), true, "Cmd+q".into())?,
        ])?,
        &Submenu::with_items(app, i18n::text(app, "native.file"), true, &[
            &MenuItem::with_id(app, ADD_TORRENT_MENU_ID, i18n::text(app, "native.addTorrentFile"), true, "Cmd+o".into())?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, Some(i18n::text(app, "modals.common.close").as_str()))?,
        ])?,
        &Submenu::with_items(app, i18n::text(app, "native.edit"), true, &[
            &PredefinedMenuItem::select_all(app, Some(i18n::text(app, "native.selectAll").as_str()))?,
            &PredefinedMenuItem::cut(app, Some(i18n::text(app, "native.cut").as_str()))?,
            &PredefinedMenuItem::copy(app, Some(i18n::text(app, "native.copy").as_str()))?,
            &PredefinedMenuItem::paste(app, Some(i18n::text(app, "native.paste").as_str()))?,
        ])?,
        &Submenu::with_items(app, i18n::text(app, "native.view"), true, &[
            &PredefinedMenuItem::fullscreen(app, Some(i18n::text(app, "native.fullScreen").as_str()))?
        ])?,
        &Submenu::with_items(app, i18n::text(app, "native.window"), true, &[
            &PredefinedMenuItem::minimize(app, Some(i18n::text(app, "native.minimize").as_str()))?,
            // zoom missing ??
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, Some(i18n::text(app, "modals.common.close").as_str()))?,
        ])?,
    ])
}

/// Handles "File > Add Torrent File…": brings the main window to the front and
/// asks it to open the "add torrent" dialog.
pub fn add_torrent_from_menu(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        // The main window was closed to the tray. Reopen it; its page is not
        // loaded yet and cannot receive the event, so the user picks the menu again.
        tray::toggle_main_window(app, None);
        return;
    };
    if !window.is_visible().unwrap_or(false) {
        // Shows the window and keeps the tray's show/hide item in step.
        tray::toggle_main_window(app, Some(window.clone()));
    }
    window.unminimize().ok();
    window.set_focus().ok();
    window.emit_to("main", ADD_TORRENT_EVENT, ()).ok();
}
