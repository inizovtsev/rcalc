use std::fmt::Debug;

use eframe::egui::{Rect, Vec2};

#[cfg(not(target_arch = "wasm32"))]
pub fn get_text_from_clipboard(cb: impl FnOnce(String) + 'static) {
    use arboard::Clipboard;

    _ = Clipboard::new().map(|mut clipboard| clipboard.get_text().map(|data| cb(data)));
}

#[cfg(target_arch = "wasm32")]
pub fn get_text_from_clipboard(cb: impl FnOnce(String) + 'static) {
    let Some(clipboard) = web_sys::window().and_then(|w| Some(w.navigator().clipboard())) else {
        return;
    };

    let promise = clipboard.read_text();
    let future = async move {
        let res = promise.await;

        match res {
            Ok(js) => {
                if let Some(s) = js.as_string() {
                    cb(s);
                }
            }
            Err(js_err) => {
                log::error!("Paste action failed: {:?}", js_err.as_string());
            }
        }
    };
    wasm_bindgen_futures::spawn_local(future);
}

#[allow(unused)]
pub struct ResponseDebugWrapper<'r>(&'r egui::Response, &'r egui::Ui);

impl<'r> Debug for ResponseDebugWrapper<'r> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let r = self.0;
        let ui = self.1;

        write!(f, "Response{{")?;
        if r.clicked() {
            write!(f, " click-else")?;
        }
        if r.secondary_clicked() {
            write!(f, " sec-click")?;
        }
        if r.clicked_elsewhere() {
            write!(f, " click")?;
        }
        if r.sense.senses_drag() {
            write!(f, " sense-drag")?;
        }
        if r.hovered() {
            write!(f, " hover")?;
        }
        if ui.input(|i| i.pointer.any_pressed()) {
            write!(f, " any-pressed")?;
        }
        if ui.is_being_dragged(r.id) {
            write!(f, " being-drag")?;
        }
        write!(f, " }}")
    }
}

pub fn draw_rect(ui: &egui::Ui, pos: Vec2, size: Vec2) {
    use egui::Color32;
    use egui::Pos2;

    let painter = ui.painter();

    let mut inline_color = Color32::BLUE;
    inline_color[3] = 0;

    painter.rect(
        Rect::from_min_size(Pos2::ZERO + pos, size),
        0.5,
        inline_color,
        egui::Stroke::new(0.5, Color32::BLUE),
        egui::StrokeKind::Middle,
    );
}

pub fn get_build_time() -> String {
    let Some(time) = option_env!("BUILD_TIME") else {
        return "NA".to_owned();
    };
    let Ok(time) = time.parse() else {
        return "NA".to_owned();
    };
    let Some(time) = chrono::DateTime::from_timestamp_secs(time) else {
        return "NA".to_owned();
    };

    time.to_rfc3339()
}
