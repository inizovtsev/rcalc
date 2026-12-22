// Prevent console window in addition to App window in Windows release
// builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;

#[cfg(not(target_arch = "wasm32"))]
use {chrono::Local, egui::IconData, log::error};

mod app;
#[cfg(not(target_arch = "wasm32"))]
mod args;
mod helpers;
mod highlighter;
mod ui;

/**------------------------------------------------------------------------
 *                           MAIN
 *------------------------------------------------------------------------**/

#[cfg(not(target_arch = "wasm32"))]
const IS_IN_WASM: bool = false;
#[cfg(target_arch = "wasm32")]
const IS_IN_WASM: bool = true;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let Some(args) = args::Args::new() else {
        return Ok(());
    };

    let log_filter = if args.verbose {
        "egui_test_02=debug"
    } else {
        ""
    };

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_filter))
        .format(|buf, record| {
            writeln!(
                buf,
                "{} [{}] {} - {}",
                Local::now().format("%H:%M:%S%.3f"),
                record.level(),
                record.metadata().target(),
                record.args()
            )
        })
        .init();

    let icon_bytes = include_bytes!("../common_assets/icons/256x256.png");
    let icon_image = match eframe::icon_data::from_png_bytes(icon_bytes) {
        Ok(data) => data,
        Err(err) => {
            error!("Cannot init image data: {}", err);
            IconData::default()
        }
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 480.0])
            .with_icon(icon_image),

        run_and_return: false,
        ..Default::default()
    };
    eframe::run_native(
        "RCalc",
        options,
        Box::new(|cc| Ok(Box::new(app::RCalcApp::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    // Redirect `log` message to `console.log` and friends:
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("Failed to find the_canvas_id")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id was not a HtmlCanvasElement");

        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(app::RCalcApp::new(cc)))),
            )
            .await;

        // Remove the loading text and spinner:
        if let Some(loading_text) = document.get_element_by_id("loading_text") {
            match start_result {
                Ok(()) => {
                    loading_text.remove();
                }
                Err(err) => {
                    loading_text.set_inner_html(
                        "<p> The app has crashed. See the developer console for details. </p>",
                    );
                    panic!("Failed to start eframe: {err:?}");
                }
            }
        }
    });
}
