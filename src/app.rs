use crate::open_file_entry::OpenFileEntries;
use crate::open_file_entry::OpenFileEntry;
use crate::template;
use relm4::WidgetTemplate;
use relm4::actions::{AccelsPlus, RelmAction, RelmActionGroup};
use relm4::adw;
use relm4::adw::TabPage;
use relm4::adw::prelude::AdwApplicationWindowExt;
use relm4::component;
use relm4::gtk;
use relm4::gtk::TextView;
use relm4::gtk::prelude::ButtonExt;
use relm4::gtk::prelude::TextViewExt;
use relm4::gtk::prelude::WidgetExt;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller};
use relm4_components::open_dialog::{
    OpenDialog, OpenDialogMsg, OpenDialogMulti, OpenDialogResponse, OpenDialogSettings,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct AppModel {
    open_file_dialog: Controller<OpenDialogMulti>,
    open_file_in_place_dialog: Controller<OpenDialog>,
    open_file_entries: OpenFileEntries,
    text_views: HashMap<TabPage, TextView>,
}

#[derive(Debug)]
pub enum Msg {
    OpenFileDialog,
    OpenFileInPlaceDialog,
    CancelFileDialog,
    OpenFiles(Vec<PathBuf>),
    OpenFileInPlace(PathBuf),
}

#[component(pub)]
impl Component for AppModel {
    type Input = Msg;
    type Output = ();
    type Init = ();

    type CommandOutput = ();

    view! {
        main_window = adw::ApplicationWindow {
            #[wrap(Some)]
            set_content = &adw::ToolbarView {
                add_top_bar = &adw::HeaderBar {
                    #[wrap(Some)]
                    set_title_widget = &adw::WindowTitle {
                        set_title: "Example: Load File into Current Tab",
                    },
                },
                #[wrap(Some)]
                #[name(view_stack)]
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
                        },
                    }
                }
            },
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let open_file_dialog = OpenDialogMulti::builder()
            .transient_for_native(&root)
            .launch(OpenDialogSettings::default())
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(paths) => Msg::OpenFiles(paths),
                OpenDialogResponse::Cancel => Msg::CancelFileDialog,
            });
        let open_file_in_place_dialog = OpenDialog::builder()
            .transient_for_native(&root)
            .launch(OpenDialogSettings::default())
            .forward(sender.input_sender(), |response| match response {
                OpenDialogResponse::Accept(path) => Msg::OpenFileInPlace(path),
                OpenDialogResponse::Cancel => Msg::CancelFileDialog,
            });

        let model = Self {
            open_file_dialog,
            open_file_in_place_dialog,
            open_file_entries: Default::default(),
            text_views: Default::default(),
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
            Msg::OpenFileInPlaceDialog => {
                // GOTCHA: make sure file opening works as expected even
                //     when there is not opened tabs at the moment
                if self.open_file_entries.is_empty() {
                    open_file_dialog(&self.open_file_dialog)
                } else {
                    open_file_dialog(&self.open_file_in_place_dialog)
                }
            }
            Msg::CancelFileDialog => {}
            Msg::OpenFiles(path_bufs) => open_files(self, path_bufs, &widgets.tab_view),
            Msg::OpenFileInPlace(path_buf) => open_file_in_place(self, path_buf, &widgets.tab_view),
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

fn open_file_dialog<Dialog: Component<Input = OpenDialogMsg>>(dialog: &Controller<Dialog>) {
    dialog.emit(OpenDialogMsg::Open);
}

fn open_files(model: &mut AppModel, path_bufs: Vec<PathBuf>, tab_view: &adw::TabView) {
    path_bufs
        .into_iter()
        .for_each(|path_buf| open_file(model, path_buf, tab_view));
}

fn open_file(model: &mut AppModel, path: impl AsRef<Path>, tab_view: &adw::TabView) {
    let entry = OpenFileEntry::load(&path)
        // TODO: add error processing for loaded entries.
        .unwrap_or_else(|_| {
            panic!(
                "Expect to loaded open file entry but got error for {:?} path",
                path.as_ref()
            )
        });

    let opened_file = template::OpenedFile::init(());
    opened_file.text_view.set_buffer(Some(&entry.text_buf));

    let tab_page = tab_view.append(opened_file.as_ref());
    tab_page.set_title(&entry.file_name);

    model.text_views.insert(tab_page, opened_file.text_view);
    model.open_file_entries.push_back(entry);
}

fn open_file_in_place(model: &mut AppModel, path: impl AsRef<Path>, tab_view: &adw::TabView) {
    let entry = OpenFileEntry::load(&path)
        // TODO: add error processing for loaded entries.
        .unwrap_or_else(|_| {
            panic!(
                "Expect to loaded open file entry but got error for {:?} path",
                path.as_ref()
            )
        });

    if let Some(tab_page) = tab_view.selected_page()
        && let Some(text_view) = model.text_views.get(&tab_page)
    {
        tab_page.set_title(&entry.file_name);
        text_view.set_buffer(Some(&entry.text_buf));

        model.open_file_entries.push_back(entry);
    }

    // TODO: don't forget to remove replaced OpenFileEntry from model.open_file_entries!!!
}
