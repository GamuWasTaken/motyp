fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions::default();

    eframe::run_native(
        "Motyp Studio",
        native_options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct App {
    sidepanel_is_expanded: bool,
    text: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

/* TODO

- add render x frame to tool api
- add metadata based input requests from .typ to tool
- make form generator based on the schema extracted from the tool

*/
impl eframe::App for App {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("data").show_collapsible(ui, &mut self.sidepanel_is_expanded, |ui| {
            ui.horizontal(|ui| {
                ui.label("Input");
                ui.text_edit_singleline(&mut self.text);
            })
        });
        egui::Panel::bottom("timeline").show(ui, |ui| {
            //
            ui.label("Timeline");
        });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.checkbox(&mut self.sidepanel_is_expanded, "Expand");
            ui.horizontal(|ui| {
                ui.label("Input");
                ui.text_edit_singleline(&mut self.text)
            });
        });
    }
}
