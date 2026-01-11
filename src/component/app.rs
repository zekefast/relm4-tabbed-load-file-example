use crate::open_file_entry::OpenFileEntry;
use crate::open_file_entry::{LoadError, OpenFileEntries, OpenFilePath};
use crate::template;
use page_data_payload::{get_open_file_path_data, set_open_file_path_data};
use relm4::WidgetTemplate;
use relm4::actions::{AccelsPlus, RelmAction, RelmActionGroup};
use relm4::adw;
use relm4::adw::prelude::{AdwApplicationWindowExt, TextBufferExt};
use relm4::component;
use relm4::gtk;
use relm4::gtk::TextView;
use relm4::gtk::glib;
use relm4::gtk::glib::WeakRef;
use relm4::gtk::prelude::ButtonExt;
use relm4::gtk::prelude::ObjectExt;
use relm4::gtk::prelude::TextViewExt;
use relm4::gtk::prelude::WidgetExt;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller};
use relm4_components::open_dialog::{
    OpenDialog, OpenDialogMsg, OpenDialogMulti, OpenDialogResponse, OpenDialogSettings,
};
use std::path::{Path, PathBuf};
use relm4_components::open_button::{OpenButton, OpenButtonSettings};

const MAX_RECENT_FILES: usize = 10;

static RECENT_FILES_FILE_NAME: &str = ".recent_files";

pub struct App {
    open_file_button: Controller<OpenButton>,
    open_file_dialog: Controller<OpenDialogMulti>,
    open_file_in_place_dialog: Controller<OpenDialog>,
    open_file_entries: OpenFileEntries<WeakRef<TextView>>,
}

#[derive(Debug)]
pub enum Msg {
    OpenFileDialog,
    OpenFileInPlaceDialog,
    CancelFileDialog,
    OpenFile(PathBuf),
    OpenFiles(Vec<PathBuf>),
    OpenFileInPlace(PathBuf),
    CloseFile(OpenFilePath),
}

#[component(pub)]
impl Component for App {
    type Input = Msg;
    type Output = ();
    type Init = ();

    type CommandOutput = ();

    view! {
        main_window = adw::ApplicationWindow {
            #[wrap(Some)]
            #[name(toas_overlay)]
            set_content = &adw::ToastOverlay {
                #[wrap(Some)]
                set_child = &adw::ToolbarView {
                    add_top_bar = &adw::HeaderBar {
                        pack_start: model.open_file_button.widget(),
                        #[wrap(Some)]
                        set_title_widget = &adw::WindowTitle {
                            set_title: "Example: Load File into Current Tab",
                        },
                    },
                    #[wrap(Some)]
                    set_content = if model.open_file_entries.is_empty() {
                        adw::StatusPage {
                            set_title: "Open File",
                            set_description: Some("Select File to Open in the Tab.\nYou can select multiple files."),
                            set_icon_name: Some("document-open"),
                            #[wrap(Some)]
                            set_child = &gtk::Button {
                                set_label: "Open",
                                set_halign: gtk::Align::Center,
                                set_valign: gtk::Align::Center,
                                add_css_class: "suggested-action",
                                connect_clicked => Msg::OpenFileDialog,
                            },
                        }
                    } else {
                        adw::ToolbarView {
                            #[name(tab_bar)]
                            add_top_bar = &adw::TabBar {
                            },
                            #[wrap(Some)]
                            #[name(tab_view)]
                            set_content = &adw::TabView {
                                connect_close_page[sender] => move |_tab_view, tab_page| {
                                    emit_close_file_msg(&sender, tab_page);
                                    glib::signal::Propagation::Proceed
                                },
                            },
                        }
                    },
                },
            }
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let open_dialog_settings = OpenDialogSettings::default();

        let open_file_button = OpenButton::builder()
            .launch(OpenButtonSettings {
                dialog_settings: open_dialog_settings.clone(),
                icon: None,
                text: "Open file",
                recently_opened_files: Some(RECENT_FILES_FILE_NAME),
                max_recent_files: MAX_RECENT_FILES,
            })
            .forward(sender.input_sender(), Msg::OpenFile);
        let open_file_dialog = OpenDialogMulti::builder()
            .transient_for_native(&root)
            .launch(open_dialog_settings.clone())
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(paths) => Msg::OpenFiles(paths),
                OpenDialogResponse::Cancel => Msg::CancelFileDialog,
            });
        let open_file_in_place_dialog = OpenDialog::builder()
            .transient_for_native(&root)
            .launch(open_dialog_settings.clone())
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(path) => Msg::OpenFileInPlace(path),
                OpenDialogResponse::Cancel => Msg::CancelFileDialog,
            });

        let model = Self {
            open_file_button,
            open_file_dialog,
            open_file_in_place_dialog,
            open_file_entries: Default::default(),
        };
        let widgets = view_output!();

        widgets.tab_bar.set_view(Some(&widgets.tab_view));

        let app = relm4::main_adw_application();
        app.set_accelerators_for_action::<OpenFileAction>(&["<Primary>O"]);
        app.set_accelerators_for_action::<OpenFileInPlaceAction>(&["<Primary><Shift>O"]);

        let sender_action = sender.clone();
        let open_file_action: RelmAction<OpenFileAction> = RelmAction::new_stateless(move |_| {
            sender_action.input(Msg::OpenFileDialog);
        });
        let sender_action = sender.clone();
        let open_file_in_place_action: RelmAction<OpenFileInPlaceAction> =
            RelmAction::new_stateless(move |_| {
                sender_action.input(Msg::OpenFileInPlaceDialog);
            });

        let mut group = RelmActionGroup::<WindowActionGroup>::new();
        group.add_action(open_file_action);
        group.add_action(open_file_in_place_action);
        group.register_for_widget(&widgets.main_window);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            Msg::OpenFileDialog => open_file_dialog(&self.open_file_dialog),
            Msg::OpenFileInPlaceDialog => open_file_in_place_dialog(self),
            Msg::CancelFileDialog => {}
            Msg::OpenFile(path_buf) => open_file(widgets, path_buf, &mut |widgets, entry| {
                open_entry_in_new(self, widgets, entry)
            }),
            Msg::OpenFiles(path_bufs) => open_files(widgets, path_bufs, &mut |widgets, entry| {
                open_entry_in_new(self, widgets, entry)
            }),
            Msg::OpenFileInPlace(path_buf) => {
                open_file(widgets, path_buf, &mut |widgets, entry| {
                    open_entry_in_place(self, widgets, &sender, entry)
                })
            }
            Msg::CloseFile(open_file_path) => close_file(self, open_file_path),
        }

        self.update_view(widgets, sender);
    }
}

relm4::new_action_group!(WindowActionGroup, "win");
relm4::new_stateless_action!(OpenFileAction, WindowActionGroup, "app.open_file");
relm4::new_stateless_action!(
    OpenFileInPlaceAction,
    WindowActionGroup,
    "app.open_file_in_place"
);

fn open_file_in_place_dialog(model: &mut App) {
    // GOTCHA: make sure file opening works as expected even
    //     when there is not opened tabs at the moment
    if model.open_file_entries.is_empty() {
        open_file_dialog(&model.open_file_dialog)
    } else {
        open_file_dialog(&model.open_file_in_place_dialog)
    }
}

fn open_file_dialog<Dialog: Component<Input = OpenDialogMsg>>(dialog: &Controller<Dialog>) {
    dialog.emit(OpenDialogMsg::Open);
}

fn open_files(
    widgets: &mut <App as Component>::Widgets,
    path_bufs: Vec<PathBuf>,
    open_in_mode: &mut impl FnMut(&mut <App as Component>::Widgets, OpenFileEntry),
) {
    path_bufs
        .into_iter()
        .for_each(|path_buf| open_file(widgets, path_buf, open_in_mode));
}

fn open_file(
    widgets: &mut <App as Component>::Widgets,
    path: impl AsRef<Path>,
    open_in_mode: &mut impl FnMut(&mut <App as Component>::Widgets, OpenFileEntry),
) {
    let entry = match OpenFileEntry::load(&path) {
        Ok(entry) => entry,
        Err(err) => {
            show_file_load_error(&widgets.toas_overlay, path, err);
            return;
        }
    };

    open_in_mode(widgets, entry);
}

fn open_entry_in_new(
    model: &mut App,
    widgets: &mut <App as Component>::Widgets,
    entry: OpenFileEntry,
) {
    let text_buf = gtk::TextBuffer::new(None);
    text_buf.set_text(&entry.content);

    let opened_file = template::OpenedFile::init(());
    opened_file.text_view.set_buffer(Some(&text_buf));

    let tab_page = widgets.tab_view.append(opened_file.as_ref());

    populate_tab_page(model, &tab_page, entry, opened_file.text_view.downgrade());
}

fn open_entry_in_place(
    model: &mut App,
    widgets: &mut <App as Component>::Widgets,
    sender: &ComponentSender<App>,
    entry: OpenFileEntry,
) {
    if let Some(tab_page) = widgets.tab_view.selected_page()
        && let Some(open_file_path) = get_open_file_path_data(&tab_page)
        && let Some((_, weak_ref)) = model.open_file_entries.get(&open_file_path)
        && let Some(text_view) = weak_ref.upgrade()
    {
        emit_close_file_msg(sender, &tab_page);
        text_view.buffer().set_text(&entry.content);
        populate_tab_page(model, &tab_page, entry, text_view.downgrade());
    }
}

fn populate_tab_page(
    model: &mut App,
    tab_page: &adw::TabPage,
    entry: OpenFileEntry,
    text_view: WeakRef<TextView>,
) {
    tab_page.set_title(&entry.file_name);
    tab_page.set_tooltip(&entry.path);
    set_open_file_path_data(tab_page, entry.path.clone());

    model
        .open_file_entries
        .insert(entry.path.clone(), (entry, text_view));
}

fn show_file_load_error(toast_overlay: &adw::ToastOverlay, path: impl AsRef<Path>, err: LoadError) {
    let msg = format!("Couldn't open {:?} file!", path.as_ref());
    let terminal_msg = format!("{} Error: {:?}", &msg, err);
    let toast_msg = format!("{} See output in terminal for details.", &msg);

    eprintln!("{terminal_msg}");
    toast_overlay.add_toast(adw::Toast::new(&toast_msg));
}

fn emit_close_file_msg(sender: &ComponentSender<App>, tab_page: &adw::TabPage) {
    if let Some(open_file_path) = get_open_file_path_data(tab_page) {
        sender.input(Msg::CloseFile(open_file_path));
    }
}

fn close_file(model: &mut App, open_file_path: OpenFilePath) {
    model.open_file_entries.remove(&open_file_path);
}

pub(crate) mod page_data_payload {
    use crate::open_file_entry::OpenFilePath;
    use relm4::adw;
    use relm4::adw::prelude::ObjectExt;

    static DATA_OPENED_FILE_PATH_KEY: &str = "opened-file-path";

    pub(crate) fn set_open_file_path_data(tab_page: &adw::TabPage, path: OpenFilePath) {
        unsafe { tab_page.set_data(DATA_OPENED_FILE_PATH_KEY, path) };
    }

    pub(crate) fn get_open_file_path_data(tab_page: &adw::TabPage) -> Option<OpenFilePath> {
        unsafe { tab_page.steal_data::<OpenFilePath>(DATA_OPENED_FILE_PATH_KEY) }
    }
}
