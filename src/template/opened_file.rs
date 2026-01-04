use relm4::WidgetTemplate;
use relm4::gtk;
use relm4::gtk::prelude::TextViewExt;
use relm4::gtk::prelude::WidgetExt;
use relm4::widget_template;

#[widget_template(pub(crate))]
impl WidgetTemplate for OpenedFile {
    view! {
        gtk::ScrolledWindow {
            set_hexpand: true,
            set_vexpand: true,

            #[wrap(Some)]
            #[name(text_view)]
            set_child = &gtk::TextView {
                set_monospace: true,
                set_wrap_mode: gtk::WrapMode::None,
            },
        }
    }
}
