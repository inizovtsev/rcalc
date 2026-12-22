use egui::{Id, Modal};

/**------------------------------------------------------------------------
 *                           EditTextModal
 *------------------------------------------------------------------------**/

pub struct EditTextModal {
    id: egui::Id,

    title: String,
    value: String,
    closed: bool,

    on_save: Box<dyn FnMut(&String)>,
}

impl EditTextModal {
    pub fn new(
        title: impl Into<String>,
        value: impl Into<String>,
        on_save: impl FnMut(&String) + 'static,
    ) -> Self {
        let title = title.into();
        Self {
            id: Id::unique(format!("EditTextModal-{title}")),
            title: title,
            value: value.into(),
            on_save: Box::new(on_save),
            closed: false,
        }
    }

    pub fn show_if_needed(ui: &mut egui::Ui, modal: &mut Option<Self>) {
        match modal {
            Some(m) => {
                if !m.closed {
                    m.ui(ui);
                } else {
                    *modal = None
                }
            }
            None => {}
        };
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let modal = Modal::new(self.id).show(ui.ctx(), |ui| {
            ui.set_width(250.0);
            ui.heading(&self.title);
            ui.text_edit_singleline(&mut self.value);
            ui.separator();

            egui::Sides::new().show(
                ui,
                |_ui| {},
                |ui| {
                    if ui.button("Save").clicked() {
                        (self.on_save)(&self.value);

                        ui.close();
                    }
                    if ui.button("Cancel").clicked() {
                        // You can call `ui.close()` to close the modal.
                        // (This causes the current modals `should_close` to return true)
                        ui.close();
                    }
                },
            );
        });

        if modal.should_close() {
            self.closed = true;
        }
    }
}

/**------------------------------------------------------------------------
 *                           YesNoModal
 *------------------------------------------------------------------------**/

#[allow(unused)]
pub struct YesNoModal {
    id: egui::Id,

    title: String,
    closed: bool,

    // TODO: callback is not needed here, we can just pass `R` instead of closure
    //  and return it in `show_if_needed`
    on_ok: Box<dyn FnMut()>,
}

#[allow(unused)]
impl YesNoModal {
    pub fn new(title: impl Into<String>, on_save: impl FnMut() + 'static) -> Self {
        let title = title.into();
        let self_name = std::any::type_name::<Self>();
        Self {
            id: Id::unique(format!("{self_name}-{title}")),
            title: title,
            on_ok: Box::new(on_save),
            closed: false,
        }
    }

    pub fn show_if_needed(ui: &mut egui::Ui, modal: &mut Option<Self>) {
        match modal {
            Some(m) => {
                if !m.closed {
                    m.ui(ui);
                } else {
                    *modal = None;
                }
            }
            None => {}
        };
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let modal = Modal::new(self.id).show(ui.ctx(), |ui| {
            ui.set_width(150.0);
            ui.heading(&self.title);
            ui.separator();

            egui::Sides::new().show(
                ui,
                |_ui| {},
                |ui| {
                    if ui.button("Yes").clicked() {
                        (self.on_ok)();
                        ui.close();
                    }
                    if ui.button("No").clicked() {
                        // You can call `ui.close()` to close the modal.
                        // (This causes the current modals `should_close` to return true)
                        ui.close();
                    }
                },
            );
        });

        if modal.should_close() {
            self.closed = true;
        }
    }
}
