use iced::widget::image;
use iced::{Task, window};

use super::builds::load_picture;
use super::{Avatar, Filters, Modal, Tessera};
use crate::backend::{avatar, dialog, mrpack};
use crate::message::{Message, Tab};
use crate::shape;

impl Tessera {
    pub(super) fn handle(&mut self, message: Message) -> Task<Message> {
        let touches_builds = matches!(
            message,
            Message::Play(_)
                | Message::Join(_)
                | Message::Install(..)
                | Message::InstallPack(_)
                | Message::UpdateAll
                | Message::ToggleMod(..)
                | Message::DeleteMod(..)
                | Message::SaveBuild
                | Message::DeleteBuild
                | Message::Export
                | Message::OpenFolder(_)
        );
        if touches_builds && !self.storage_ready() {
            return Task::none();
        }
        match message {
            Message::WindowReady(id) => {
                self.window = id;
                return id.map_or(Task::none(), |id| {
                    Task::batch([Self::sync_window(id), Self::fit_window(id)])
                });
            }
            Message::WindowPosition(position) => self.window_position = position,
            Message::MonitorSize(id, Some(monitor)) => return self.on_monitor_size(id, monitor),
            Message::MonitorSize(_, None) => {}
            Message::WindowChanged(id) => return Self::sync_window(id),
            Message::WindowState(id, full) => {
                self.window_full = full;
                let shape = window::run(id, move |handle| shape::apply(handle, !full)).discard();
                return Task::batch([shape, self.remember_window(id, full)]);
            }
            Message::WindowSize(size) => self.remember_size(size),
            Message::SetLogLevel(level) => self.set_log_level(level),
            Message::OpenLogs => self.open_logs(),
            Message::ExportReport => return self.export_report(),
            Message::ReportSaved(result) => self.on_report(result),
            Message::DragWindow => {
                if let Some(id) = self.window {
                    return window::drag(id);
                }
            }
            Message::ResizeWindow(direction) => {
                if let Some(id) = self.window
                    && !self.window_full
                {
                    return window::drag_resize(id, direction);
                }
            }
            Message::Minimize => {
                if let Some(id) = self.window {
                    return window::minimize(id, true);
                }
            }
            Message::ToggleMaximize => {
                if let Some(id) = self.window {
                    return window::toggle_maximize(id);
                }
            }
            Message::Close => {
                if !self.moving {
                    self.save();
                    return iced::exit();
                }
                self.notify(tr!(
                    "Дождитесь окончания переноса сборок",
                    "Wait until the builds are moved"
                ));
            }
            Message::Escape => self.close_overlay(),
            Message::Tick => self.on_tick(),
            Message::Open(page) => return self.on_open(page),
            Message::PressTab(id) => return self.on_press_tab(id),
            Message::DragTab(x) => self.drag_tab(x),
            Message::DropTab => self.drop_tab(),
            Message::TabWidth(id, width) => {
                self.tab_widths.insert(id, width);
            }
            Message::ShowBuild(id) => {
                self.tab = Tab::Overview;
                return self.open_tab(id);
            }
            Message::Hover(key, on) => self.anims.set(key, on),
            Message::Frame => {}
            Message::UpdateAll => return self.on_update_all(),
            Message::CloseTab(id) => return self.on_close_tab(id),
            Message::BuildTab(tab) => return self.on_build_tab(tab),
            Message::ToggleServers => return self.toggle_servers(),
            Message::GameVersions(result) => return self.on_game_versions(result),
            Message::Supported(loader, result) => return self.on_supported(loader, result),
            Message::LoaderVersions(loader, mc, result) => {
                self.on_loader_versions(loader, mc, result)
            }
            Message::RetryVersions => return self.retry_versions(),
            Message::JavaScanned(found) => self.java = found,
            Message::Identified(build, kind, found) => self.identified(build, kind, found),
            Message::IconUrls(build, found) => self.on_icon_urls(build, found),
            Message::IconLoaded(url, picture) => {
                let handle = picture.map(|p| image::Handle::from_rgba(p.width, p.height, p.rgba));
                self.icons.insert(url, handle);
            }
            Message::Pinged(address, status, picture) => self.on_pinged(address, status, picture),
            Message::ToggleMenu(menu) => {
                self.menu = (self.menu != Some(menu)).then_some(menu);
                self.notifications_open = false;
            }
            Message::MenuAction(action) => {
                self.menu = None;
                return self.handle(*action);
            }
            Message::ToggleNotifications => self.toggle_notifications(),
            Message::Section(section) => {
                self.section = section;
                self.search.clear();
                return self.refresh_catalog(false);
            }
            Message::Search(text) => {
                self.search = text;
                return self.refresh_catalog(true);
            }
            Message::Category(category) => self.category = category,
            Message::IncludeCategory(tag) => {
                self.filters.include(tag);
                return self.refresh_catalog(true);
            }
            Message::ExcludeCategory(tag) => {
                self.filters.exclude(tag);
                return self.refresh_catalog(true);
            }
            Message::ToggleClient => {
                self.filters.client = !self.filters.client;
                return self.refresh_catalog(true);
            }
            Message::ToggleServer => {
                self.filters.server = !self.filters.server;
                return self.refresh_catalog(true);
            }
            Message::ResetFilters => {
                self.filters = Filters::default();
                return self.refresh_catalog(false);
            }
            Message::NextPage => return self.on_next_page(),
            Message::PreviousPage => return self.on_previous_page(),
            Message::SortInstalled(sort) => self.installed_sort = sort,
            Message::Sort(sort) => {
                self.sort = sort;
                return self.refresh_catalog(false);
            }
            Message::RunSearch(generation) => return self.run_search(generation),
            Message::SearchDone(generation, result) => self.on_search_done(generation, result),
            Message::Install(kind, slug) => return self.on_install(kind, slug),
            Message::Installed(build, requested, result) => {
                return self.on_installed(build, requested, result);
            }
            Message::UpdatesFound(build, found) => self.on_updates_found(build, found),
            Message::ToggleMod(kind, slug) => return self.on_toggle_mod(kind, slug),
            Message::DeleteMod(kind, slug) => return self.on_delete_mod(kind, slug),
            Message::ContentKind(kind) => return self.on_content_kind(kind),
            Message::OpenImport => self.modal = Some(Modal::Import(String::new())),
            Message::ImportPath(path) => {
                if let Some(Modal::Import(value)) = &mut self.modal {
                    *value = path;
                }
            }
            Message::PickPack => {
                return Task::perform(dialog::pick_mrpack(), Message::PackPicked);
            }
            Message::PackPicked(result) => return self.on_pack_picked(result),
            Message::ImportFile => return self.on_import_file(),
            Message::FileDropped(path)
                if matches!(self.modal, Some(Modal::Build(_))) && avatar::is_picture(&path) =>
            {
                self.hovering_file = false;
                return load_picture(path);
            }
            Message::FileDropped(path) => return self.on_file_dropped(path),
            Message::FileHover(hovering) => self.hovering_file = hovering,
            Message::ModAdded(id, build, result) => return self.on_mod_added(id, build, result),
            Message::InstallPack(slug) => {
                return self.start_import(mrpack::Source::Project(slug));
            }
            Message::Import(event) => return self.on_import(event),
            Message::Group(group) => self.group = group,
            Message::LibrarySearch(text) => self.library_search = text,
            Message::NewGroup => self.modal = Some(Modal::Group(String::new())),
            Message::GroupName(name) => {
                if let Some(Modal::Group(value)) = &mut self.modal {
                    *value = name.chars().take(24).collect();
                }
            }
            Message::SaveGroup => self.save_group(),
            Message::NewBuild => return self.on_new_build(),
            Message::EditBuild(id) => self.on_edit_build(id),
            Message::Form(field) => return self.on_form(field),
            Message::SaveBuild => return self.save_build(),
            Message::PickAvatar => {
                return Task::perform(dialog::pick_picture(), Message::AvatarPicked);
            }
            Message::AvatarPicked(result) => return self.on_avatar_picked(result),
            Message::AvatarLoaded(result) => self.on_avatar_loaded(result),
            Message::RemoveAvatar => {
                if let Some(Modal::Build(form)) = &mut self.modal {
                    form.avatar = Avatar::Keep(None);
                }
            }
            Message::DeleteBuild => self.delete_build(),
            Message::CloseModal => self.close_overlay(),
            Message::NewServer => self.on_new_server(),
            Message::ServerAddress(text) => {
                if let Some(Modal::Server { address, .. }) = &mut self.modal {
                    *address = text.trim().to_string();
                }
            }
            Message::ServerBuild(name) => self.on_server_build(name),
            Message::SaveServer => return self.save_server(),
            Message::RemoveServer(address) => self.remove_server(address),
            Message::Play(build) => return self.play(build, None),
            Message::Join(address) => return self.join(address),
            Message::Stop => return self.stop_game(),
            Message::OpenExport(build) => self.on_open_export(build),
            Message::ExportPath(text) => {
                if let Some(Modal::Export { path, .. }) = &mut self.modal {
                    *path = text;
                }
            }
            Message::ExportSettings(on) => {
                if let Some(Modal::Export { settings, .. }) = &mut self.modal {
                    *settings = on;
                }
            }
            Message::ExportWorlds(on) => {
                if let Some(Modal::Export { worlds, .. }) = &mut self.modal {
                    *worlds = on;
                }
            }
            Message::PickExport => return self.pick_export(),
            Message::ExportPicked(result) => self.on_export_picked(result),
            Message::Export => return self.start_export(),
            Message::Exported(path, result) => self.on_exported(path, result),
            Message::ShowLogs(id) => return self.show_logs(id),
            Message::Stopped(result) => {
                if let Err(error) = result {
                    self.notify(trf!(
                        "Не удалось остановить игру: {error}",
                        "Couldn't stop the game: {error}"
                    ));
                }
            }
            Message::Game(build, event) => return self.on_game(build, event),
            Message::Account => self.on_account(),
            Message::SignIn => return self.sign_in(),
            Message::SignOut(uuid) => return self.sign_out(uuid),
            Message::SetLanguage(language) => self.set_language(language),
            Message::PingEvery(seconds) => self.set_ping_every(seconds),
            Message::PingTimeout(seconds) => return self.set_ping_timeout(seconds),
            Message::PingDue => return self.ping_servers(),
            Message::ToggleSection(pinned) => self.toggle_section(pinned),
            Message::TogglePin(address) => self.toggle_pin(address),
            Message::AddAccount => self.add_account(),
            Message::SwitchAccount(uuid) => return self.switch_account(uuid),
            Message::Auth(generation, step) => return self.on_auth(generation, step),
            Message::Copy(text) => return iced::clipboard::write(text),
            Message::Browse(url) => {
                if url.starts_with("https://") {
                    self.open_target(&url);
                }
            }
            Message::OpenFolder(id) => self.open_folder(id),
            Message::OpenLocation(folder) => self.open_location(folder),
            Message::ChooseFolder(folder) => return self.choose_folder(folder),
            Message::FolderPicked(folder, result) => return self.folder_picked(folder, result),
            Message::ResetFolder(folder) => return self.change_folder(folder, None),
            Message::BuildsMoved(chosen, result) => return self.builds_moved(chosen, result),
        }
        Task::none()
    }
}
