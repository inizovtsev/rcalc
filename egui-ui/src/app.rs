use std::fmt::Debug;
use std::fmt::Write as _;
use std::sync::OnceLock;
use std::{cell::RefCell, rc::Rc};

use eframe::egui::{Rect, Vec2, vec2, *};
use log::debug;

use calc_core;

use crate::ui::{
    editor::*,
    modals::*,
    text_buffers::{BufferId, BuffersDataState},
    widgets::*,
};
use crate::{IS_IN_WASM, helpers, highlighter};

const APP_SETTING_NAME: &'static str = "app_settings";
const CALC_SETTING_NAME: &'static str = "calc_settings";
const CALC_BUFFERS_SETTING_NAME: &'static str = "user_buffers";

static BUILD_TIME: OnceLock<String> = OnceLock::new();

/**------------------------------------------------------------------------
 *                           Style
 *------------------------------------------------------------------------**/

#[derive(Debug, PartialEq, serde::Deserialize, serde::Serialize, Clone, Copy)]
enum StyleMode {
    Light,
    Dark,
    Custom,
}

impl StyleMode {
    fn get_default_code_theme(&self) -> &highlighter::CodeTheme {
        match self {
            Self::Light => &highlighter::CodeTheme::NUMI_LIGHT,
            Self::Dark | Self::Custom => &highlighter::CodeTheme::NUMI_DARK,
        }
    }

    fn set_visual(&self, ui: &egui::Ui) {
        match self {
            Self::Light => {
                ui.ctx().set_visuals(egui::Visuals::light());
            }
            Self::Dark => {
                ui.ctx().set_visuals(egui::Visuals::dark());
            }
            Self::Custom => {
                let mut visual = egui::Visuals::dark();
                visual.panel_fill = egui::Color32::from_rgb(33, 34, 38);
                visual.text_edit_bg_color = Some(egui::Color32::from_rgb(33, 34, 38));

                ui.ctx().set_visuals(visual);
            }
        }
    }
}

/**------------------------------------------------------------------------
 *                           Settings
 *------------------------------------------------------------------------**/

#[derive(serde::Deserialize, serde::Serialize)]
struct AppSettings {
    show_rect: bool,
    show_fps: bool,

    style: StyleMode,
    editor_font_size: Option<f32>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            show_rect: Default::default(),
            show_fps: Default::default(),
            style: StyleMode::Dark,
            editor_font_size: None,
        }
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
struct CalcSettings {
    auto_conversation: bool,
    precision: u8,
}

impl Default for CalcSettings {
    fn default() -> Self {
        Self {
            auto_conversation: true,
            precision: 3,
        }
    }
}

/**------------------------------------------------------------------------
 *                           Actions
 *------------------------------------------------------------------------**/

enum Action {
    CreateBuffer(String),
    DeleteBuffer(BufferId),
    RenameBuffer(BufferId, String),
}

/**------------------------------------------------------------------------
 *                           Application itself
 *------------------------------------------------------------------------**/

#[derive(PartialEq)]
enum AppState {
    Calc,
    About,
    Settings,
}
pub struct RCalcApp {
    state: AppState,

    rect_pos: Vec2,
    rect_size: Vec2,
    rect_speed: Vec2,

    fps: FpsWidget,
    editor_state: CalcEditorState,

    settings: AppSettings,
    update_visuals_next_frame: bool,

    calc: Rc<RefCell<calc_core::Calc>>,
    calc_settings: CalcSettings,
    recreate_calc_next_frame: bool,

    // Actions
    actions: Rc<RefCell<Vec<Action>>>,

    // Buffers modal
    buffers_edit_chosen: Option<BufferId>,
    buffers_edit_modal_open: bool,

    // Other modals
    edit_text_modal: Option<EditTextModal>,
    delete_buffer_modal: Option<YesNoModal>,
}

impl RCalcApp {
    pub fn new(ctx: &eframe::CreationContext) -> Self {
        BUILD_TIME.get_or_init(|| helpers::get_build_time());

        let mut settings: AppSettings = Default::default();
        let mut calc_settings: CalcSettings = Default::default();
        let mut calc_buffers: Option<BuffersDataState> = None;

        if let Some(storage) = ctx.storage {
            if let Some(s) = eframe::get_value::<AppSettings>(storage, APP_SETTING_NAME) {
                settings = s;
            }

            if let Some(s) = eframe::get_value::<CalcSettings>(storage, CALC_SETTING_NAME) {
                calc_settings = s;
            }

            if let Some(b) =
                eframe::get_value::<BuffersDataState>(storage, CALC_BUFFERS_SETTING_NAME)
            {
                calc_buffers = Some(b);
            }
        }

        let editor = CalcEditorState::new("CalcEditor", calc_buffers);

        Self {
            // Blue box
            rect_pos: vec2(10., 10.),
            rect_size: vec2(30., 30.),
            rect_speed: vec2(50., 50.),

            fps: Default::default(),

            editor_state: editor,
            state: AppState::Calc,

            settings,

            // set initial visuals
            update_visuals_next_frame: true,

            calc: Rc::new(RefCell::new(Self::make_calc_from_settings(&calc_settings))),
            calc_settings,
            recreate_calc_next_frame: false,

            buffers_edit_modal_open: false,
            buffers_edit_chosen: None,
            edit_text_modal: Default::default(),
            delete_buffer_modal: Default::default(),

            actions: Default::default(),
        }
    }

    fn make_calc_from_settings(s: &CalcSettings) -> calc_core::Calc {
        let mut calc = calc_core::Calc::new(calc_core::features::ALL);
        calc.set_auto_conversation(s.auto_conversation);
        calc.set_decimals(s.precision);

        calc
    }

    fn handle_actions(&mut self) {
        let mut actions = self.actions.borrow_mut();

        for a in actions.iter().rev() {
            match a {
                Action::CreateBuffer(name) => {
                    self.editor_state.create_new_buffer(name);
                }
                Action::DeleteBuffer(buffer_id) => {
                    self.editor_state.delete_buffer(*buffer_id);
                }
                Action::RenameBuffer(buffer_id, name) => {
                    self.editor_state.rename_buffer(*buffer_id, name);
                }
            }
        }

        actions.clear();
    }

    fn update(&mut self, app_rect: &egui::Rect) {
        self.fps.register_draw_call();
        if self.settings.show_rect {
            self.calc_blue_box_position(app_rect);
        };

        if self.state == AppState::Calc && self.recreate_calc_next_frame {
            let new_calc = Self::make_calc_from_settings(&self.calc_settings);
            self.calc.replace(new_calc);

            self.recreate_calc_next_frame = false;

            // Enforce data recalculation
            self.editor_state.calc_exp.borrow_mut().enforce_changed();
        }

        self.handle_actions();

        self.calc();
    }

    fn calc(&mut self) {
        let calc_exp = self.editor_state.calc_exp.clone();
        let exp_buf_ref = calc_exp.borrow();
        if !exp_buf_ref.changed_since(&self.editor_state.results_calc_ts) {
            return;
        }

        let exp = exp_buf_ref.as_str();

        let calc = self.calc.borrow();
        let mut session = calc.new_session();

        let res_vec = self.editor_state.results_mut();
        res_vec.clear();

        for line in exp.lines() {
            if line.is_empty() {
                res_vec.push(None);
                continue;
            }

            let calc_res = session.calc_str(line);
            res_vec.push(calc_res.ok());
        }

        self.editor_state.results_calc_ts = *exp_buf_ref.last_changed_time();
    }

    fn show_settings(&mut self, ui: &mut egui::Ui, theme: &highlighter::CodeTheme) {
        let mut grid = egui::Grid::new("settings_grid")
            .num_columns(2)
            .spacing([10.0, 4.0])
            .striped(true);

        if ui.available_width() > 300. {
            grid = grid.min_col_width(200.).spacing([30.0, 4.0])
        }

        grid.show(ui, |ui| {
            //
            // App settings
            //

            ui.label(egui::RichText::new("App settings").underline());
            ui.end_row();

            ui.label("Show FPS");
            ui.checkbox(&mut self.settings.show_fps, "");
            ui.end_row();

            ui.label("Show Blue Box");
            ui.checkbox(&mut self.settings.show_rect, "");
            ui.end_row();

            let original_style = self.settings.style;
            ui.label("UI Theme");
            egui::ComboBox::new("app_style", "")
                .selected_text(format!("{:?}", self.settings.style))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.settings.style, StyleMode::Light, "Light");
                    ui.selectable_value(&mut self.settings.style, StyleMode::Dark, "Dark");
                    ui.selectable_value(&mut self.settings.style, StyleMode::Custom, "Custom");
                });
            if original_style != self.settings.style {
                self.update_visuals_next_frame = true;
            }
            ui.end_row();

            let mut font_size = self
                .settings
                .editor_font_size
                .or_else(|| theme.get_font_size())
                .unwrap_or(14.) as i32;

            ui.label("Font Size");
            if ui.add(egui::Slider::new(&mut font_size, 7..=24)).changed() {
                self.settings.editor_font_size = Some(font_size as f32);
            };

            ui.end_row();
            ui.end_row();

            //
            // Calc settings
            //

            ui.label(egui::RichText::new("Calculator settings").underline());
            ui.end_row();

            ui.label("Perform auto conversations");
            if ui
                .checkbox(&mut self.calc_settings.auto_conversation, "")
                .changed()
            {
                self.recreate_calc_next_frame = true;
            };
            ui.end_row();

            ui.label("Decimal Places");
            if ui
                .add(egui::Slider::new(&mut self.calc_settings.precision, 3..=18))
                .changed()
            {
                self.recreate_calc_next_frame = true;
            };
            ui.end_row();
        });

        ui.separator();
        if ui.button("Close Settings").clicked() {
            self.state = AppState::Calc;
        };
    }

    fn show_modals(&mut self, ui: &mut egui::Ui) {
        let modal = Modal::new(Id::unique("BufferEditModal")).show(ui.ctx(), |ui| {
            ui.set_width(250.0);

            ui.horizontal(|ui| {
                ui.set_height(200.0);
                ui.vertical(|ui| {
                    ui.set_width(150.0);
                    ui.label("Buffers:");
                    ui.separator();

                    for (id, name, _) in self.editor_state.user_buffers_names_iter() {
                        ui.selectable_value(&mut self.buffers_edit_chosen, Some(id), name);
                    }
                });
                ui.vertical(|ui| {
                    ui.label("Actions:");
                    ui.separator();

                    if ui.button("New").clicked() {
                        self.edit_text_modal = Some(EditTextModal::new("Create new buffer", "", {
                            let actions = self.actions.clone();
                            move |res| {
                                actions
                                    .borrow_mut()
                                    .push(Action::CreateBuffer(res.to_owned()));
                            }
                        }));
                    };

                    if ui.button("Rename").clicked() && self.buffers_edit_chosen.is_some() {
                        self.edit_text_modal = Some(EditTextModal::new(
                            "Rename",
                            self.editor_state
                                .get_buffer_name(self.buffers_edit_chosen.unwrap())
                                .unwrap_or("".into()),
                            {
                                let actions = self.actions.clone();
                                // use Default here because it cannot be renamed
                                let chosen_buf =
                                    self.buffers_edit_chosen.unwrap_or(BufferId::Default);
                                move |res| {
                                    actions
                                        .borrow_mut()
                                        .push(Action::RenameBuffer(chosen_buf, res.to_owned()));
                                }
                            },
                        ));
                    };

                    if ui.button("Delete").clicked() && self.buffers_edit_chosen.is_some() {
                        self.delete_buffer_modal = Some(YesNoModal::new("Delete this buffer?", {
                            let actions = self.actions.clone();
                            // use Default here because it cannot be deleted
                            let chosen_buf = self.buffers_edit_chosen.unwrap_or(BufferId::Default);

                            move || {
                                actions.borrow_mut().push(Action::DeleteBuffer(chosen_buf));
                            }
                        }));
                    }
                });
            });

            ui.separator();

            egui::Sides::new().show(
                ui,
                |_ui| {},
                |ui| {
                    if ui.button("Close").clicked() {
                        ui.close();
                    }
                },
            );
        });

        if modal.should_close() {
            self.buffers_edit_modal_open = false;
        }
    }

    fn calc_blue_box_position(&mut self, app_rect: &Rect) {
        let frame_time = self.fps.last_frame_duration();

        let box_rect = Rect::from_min_size(Pos2::ZERO + self.rect_pos, self.rect_size);

        if box_rect.left() < app_rect.left() {
            self.rect_speed.x = -self.rect_speed.x;
            self.rect_pos.x = 0.;
        } else if box_rect.right() > app_rect.right() {
            self.rect_speed.x = -self.rect_speed.x;
            self.rect_pos.x -= box_rect.right() - app_rect.right();
        }

        if box_rect.top() < app_rect.top() {
            self.rect_speed.y = -self.rect_speed.y;
            self.rect_pos.y = 0.;
        } else if box_rect.bottom() > app_rect.bottom() {
            self.rect_speed.y = -self.rect_speed.y;
            self.rect_pos.y -= box_rect.bottom() - app_rect.bottom();
        }

        let instant_speed_x = self.rect_speed.x * frame_time;
        let instant_speed_y = self.rect_speed.y * frame_time;

        self.rect_pos.x += instant_speed_x;
        self.rect_pos.y += instant_speed_y;
    }
}

impl eframe::App for RCalcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.update(&ui.available_rect_before_wrap());

        let mut theme = self.settings.style.get_default_code_theme().to_owned();
        if let Some(font_size) = self.settings.editor_font_size {
            theme.set_font_size(font_size);
        }

        if self.update_visuals_next_frame {
            self.settings.style.set_visual(ui);
            self.update_visuals_next_frame = false;
        }

        // TODO: add mac os native menu support???
        //   e.g. <https://github.com/emilk/egui/issues/3411#issuecomment-3398463201>
        egui::CentralPanel::default().show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                if !IS_IN_WASM {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ui.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                }

                ui.menu_button("Window", |ui| {
                    if ui.button("Calc").clicked() {
                        self.state = AppState::Calc;
                    };
                    if ui.button("Settings").clicked() {
                        self.state = AppState::Settings;
                    };
                    if ui.button("About").clicked() {
                        self.state = AppState::About;
                    };
                });

                ui.separator();

                let buffer_name = self.editor_state.current_buffer_name();
                ui.menu_button(format!("Selected Buffer: {buffer_name}"), |ui| {
                    if ui.button("Default").clicked() {
                        self.editor_state.change_active_buffer(BufferId::Default);
                    };
                    if ui.button("Help").clicked() {
                        self.editor_state.change_active_buffer(BufferId::Help);
                    };

                    if self.editor_state.has_user_buffers() {
                        ui.separator();
                    }

                    let mut new_buffer: Option<BufferId> = None;
                    {
                        for (id, name, _) in self.editor_state.user_buffers_names_iter() {
                            if ui.button(name).clicked() {
                                new_buffer = Some(id);
                            };
                        }
                    }

                    if let Some(new_buffer) = new_buffer {
                        self.editor_state.change_active_buffer(new_buffer);
                    }

                    ui.separator();
                    if ui.button("Manage Buffers").clicked() {
                        self.buffers_edit_modal_open = true;
                    };
                });
            });

            match self.state {
                AppState::Calc => {
                    ui.vertical(|ui| {
                        ui.separator();

                        // TODO: calc size somehow
                        let height = ui.available_size().y - 20.;

                        let scroll = egui::ScrollArea::vertical().max_height(height);
                        scroll.show(ui, |ui| {
                            let mut editor = CalcEditor::new(&mut self.editor_state);
                            editor.code_theme(&theme);

                            ui.add_sized(ui.available_size(), editor);
                        });

                        ui.horizontal(|ui| {
                            let cursor_pos = self.editor_state.cursor_pos();
                            let mut selected = format!("Ln {}, Col {}", cursor_pos.0, cursor_pos.1);

                            if let Some(size) = self.editor_state.selected_size() {
                                _ = write!(selected, " ({} selected)", size);
                            };

                            ui.label(selected);

                            if self.settings.show_fps {
                                ui.label("|");
                                ui.add(&self.fps);
                            }
                        });
                    });
                }
                AppState::About => {
                    // Note: not sure how and why frame works in centered_and_justified what way
                    // but it looks nice, so I'm gonna keep it.
                    ui.centered_and_justified(|ui| {
                        egui::Frame::new().inner_margin(64).show(ui, |ui| {
                            ui.label("RCalc by akgor");
                            ui.label(format!(
                                "Version: {}",
                                option_env!("GIT_VERSION").unwrap_or("NA")
                            ));
                            ui.label(format!(
                                "Git hash: {}",
                                option_env!("GIT_HASH").unwrap_or("NA")
                            ));
                            if let Some(time) = BUILD_TIME.get() {
                                ui.label(format!("Build date: {}", time));
                            };
                        });
                    });
                }
                AppState::Settings => {
                    ui.vertical(|ui| {
                        ui.separator();

                        egui::ScrollArea::vertical().show(ui, |ui| {
                            self.show_settings(ui, &theme);
                        });
                    });
                }
            }
        });

        if self.buffers_edit_modal_open {
            self.show_modals(ui);
        }

        EditTextModal::show_if_needed(ui, &mut self.edit_text_modal);
        YesNoModal::show_if_needed(ui, &mut self.delete_buffer_modal);

        if self.settings.show_rect {
            helpers::draw_rect(ui, self.rect_pos, self.rect_size);

            ui.request_repaint();
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, APP_SETTING_NAME, &self.settings);
        eframe::set_value(storage, CALC_SETTING_NAME, &self.calc_settings);

        self.editor_state.flush_current_buffer();
        let buffers_data = self.editor_state.get_current_state();

        eframe::set_value(storage, CALC_BUFFERS_SETTING_NAME, &buffers_data);

        debug!("Settings are saved");
    }
}
