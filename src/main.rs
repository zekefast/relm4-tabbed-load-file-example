use relm4::RelmApp;
use tabbed_load_file_example::component::app::AppModel;

static APP_ID: &str = "com.zekefast.relm4.example.load-file.tabbed";

fn main() {
    RelmApp::new(APP_ID).run::<AppModel>(());
}
