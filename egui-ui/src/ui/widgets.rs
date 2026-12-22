use egui::{Response, Ui};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

/**------------------------------------------------------------------------
 *                           FpsWidget
 *------------------------------------------------------------------------**/

pub struct FpsWidget {
    frame_ts: Instant,
    frame_duration: f32,
    draw_calls: i32,
    frame_durations_sum: f32,
    frame_duration_avg: f32,
}

impl FpsWidget {
    pub fn register_draw_call(&mut self) {
        let now = Instant::now();
        let delta = now.duration_since(self.frame_ts);

        // Values are in seconds
        if self.frame_durations_sum >= 0.2 {
            self.frame_duration_avg = self.frame_durations_sum / self.draw_calls as f32;

            self.draw_calls = 1;
            self.frame_durations_sum = self.frame_duration;
        } else {
            self.draw_calls += 1;
            self.frame_durations_sum += self.frame_duration;
        }

        self.frame_ts = now;
        self.frame_duration = delta.as_secs_f32();
    }

    pub fn show_label(&self, ui: &mut egui::Ui) -> egui::Response {
        ui.label(format!("FPS (avg): {:.1}", 1. / self.frame_duration_avg))
    }

    pub fn last_frame_duration(&self) -> f32 {
        self.frame_duration
    }
}

impl Default for FpsWidget {
    fn default() -> Self {
        Self {
            frame_ts: Instant::now(),
            frame_duration: Default::default(),
            draw_calls: Default::default(),
            frame_durations_sum: Default::default(),
            frame_duration_avg: Default::default(),
        }
    }
}

impl egui::Widget for &FpsWidget {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show_label(ui)
    }
}
