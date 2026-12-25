use std::fmt::Write as _;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
use std::{cell::RefCell, rc::Rc};
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use eframe::egui::{Rect, vec2, *};
use log::{debug, warn};

use crate::helpers;
use crate::highlighter;
use crate::ui::text_buffers::{BufferId, BuffersDataState, TextBuffersData};

/**------------------------------------------------------------------------
 *                           Custom Text Buffer
 *                          (which tracks changes)
 *------------------------------------------------------------------------**/

#[derive(Default)]
pub struct TextEditorBuffer {
    buf: String,
    // start and end of changed characters
    changes: Vec<(usize, usize)>,
    last_changed_time: Option<Instant>,
}

impl TextEditorBuffer {
    pub fn set_data(&mut self, data: impl Into<String>) {
        self.replace_buffer(data.into());
    }

    pub fn changed_since(&self, other: &Option<Instant>) -> bool {
        match (self.last_changed_time, other) {
            (Some(last_changed), Some(other_ts)) => last_changed > *other_ts,
            _ => true,
        }
    }

    pub fn last_changed_time(&self) -> &Option<Instant> {
        &self.last_changed_time
    }

    pub fn enforce_changed(&mut self) {
        self.last_changed_time = Some(Instant::now());
    }

    pub fn clear_changes(&mut self) {
        self.changes.clear();
    }

    fn replace_buffer(&mut self, string: String) {
        self.last_changed_time = Some(Instant::now());
        self.buf = string;
    }
}

impl egui::TextBuffer for TextEditorBuffer {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        self.buf.as_str()
    }

    fn insert_text(&mut self, text: &str, char_index: text::CharIndex) -> usize {
        self.changes.push((char_index.0, 0));
        self.last_changed_time = Some(Instant::now());
        self.buf.insert_text(text, char_index)
    }

    fn delete_char_range(&mut self, char_range: std::ops::Range<text::CharIndex>) {
        self.changes.push((char_range.start.0, char_range.end.0));
        self.last_changed_time = Some(Instant::now());
        self.buf.delete_char_range(char_range)
    }

    fn clear(&mut self) {
        self.changes.push((0, self.buf.len()));
        self.last_changed_time = Some(Instant::now());
        self.buf.clear();
    }

    fn replace_with(&mut self, text: &str) {
        self.changes.push((0, self.buf.len()));
        self.last_changed_time = Some(Instant::now());
        self.buf.replace_with(text);
    }

    fn take(&mut self) -> String {
        self.buf.take()
    }

    fn type_id(&self) -> core::any::TypeId {
        core::any::TypeId::of::<Self>()
    }
}

/**------------------------------------------------------------------------
 *                           CalcEditorState
 *------------------------------------------------------------------------**/

pub struct CalcEditorState {
    pub calc_exp: Rc<RefCell<TextEditorBuffer>>,

    text_buffers: TextBuffersData,

    text_edit_id: egui::Id,
    lines: Vec<u32>,
    selection: Rc<RefCell<Option<egui::text::CCursorRange>>>,

    // position of cursor in (line, column)
    cur_pos: (usize, usize),
    selected_size: Option<usize>,

    results: Vec<Option<String>>,
    pub results_calc_ts: Option<Instant>,

    // TODO: check if this is needed
    editor_events: Rc<RefCell<Vec<egui::Event>>>,

    clear_undoes: bool,
}

impl CalcEditorState {
    pub fn new(unique_name: &str, buffers: Option<BuffersDataState>) -> Self {
        let text_buffers = TextBuffersData::from_data_state(buffers);
        let calc_exp = Rc::new(RefCell::new(TextEditorBuffer::default()));
        calc_exp
            .borrow_mut()
            .set_data(text_buffers.get_current_buf_data());

        Self {
            text_edit_id: egui::Id::unique(unique_name),
            text_buffers,
            lines: Default::default(),
            selection: Default::default(),
            editor_events: Default::default(),
            cur_pos: Default::default(),
            selected_size: Default::default(),
            calc_exp,
            results: Default::default(),
            results_calc_ts: Default::default(),
            clear_undoes: Default::default(),
        }
    }

    pub fn cursor_pos(&self) -> (usize, usize) {
        self.cur_pos
    }

    pub fn selected_size(&self) -> Option<usize> {
        self.selected_size
    }

    pub fn results_mut(&mut self) -> &mut Vec<Option<String>> {
        &mut self.results
    }

    pub fn flush_current_buffer(&mut self) {
        self.text_buffers
            .set_current_buf_data(&self.calc_exp.borrow().buf);
    }

    //
    // Text buffers
    //

    pub fn has_user_buffers(&self) -> bool {
        self.text_buffers.has_user_buffers()
    }

    pub fn create_new_buffer(&mut self, name: impl Into<String>) -> BufferId {
        self.text_buffers.create_new_buffer(name)
    }

    pub fn change_active_buffer(&mut self, buffer: BufferId) -> bool {
        if !self.text_buffers.is_current_buffer(buffer) {
            // store current string in buffer
            self.text_buffers
                .set_current_buf_data(&self.calc_exp.borrow().buf);
        }

        let changed = self.text_buffers.change_active_buffer(buffer);

        if changed {
            self.clear_undoes = true;
            self.calc_exp
                .borrow_mut()
                .set_data(self.text_buffers.get_current_buf_data());
        }

        changed
    }

    pub fn rename_buffer(&mut self, buffer: BufferId, new_name: impl Into<String>) -> bool {
        self.text_buffers.rename_buffer(buffer, new_name)
    }

    pub fn delete_buffer(&mut self, buffer: BufferId) -> bool {
        self.text_buffers
            .set_current_buf_data(&self.calc_exp.borrow().buf);

        let changed = self.text_buffers.delete_buffer(buffer);

        if changed {
            self.calc_exp
                .borrow_mut()
                .set_data(self.text_buffers.get_current_buf_data());
        }

        changed
    }

    pub fn user_buffers_names_iter(&self) -> impl Iterator<Item = (BufferId, &String, bool)> {
        self.text_buffers.user_buffers_names_iter()
    }

    pub fn current_buffer_name(&self) -> &str {
        self.text_buffers.current_buffer_name()
    }

    pub fn get_buffer_name(&self, buffer: BufferId) -> Option<&str> {
        self.text_buffers.get_buffer_name(buffer)
    }

    pub fn get_current_state(&self) -> BuffersDataState {
        self.text_buffers.get_current_state()
    }
}

/**------------------------------------------------------------------------
 *                           CalcEditor
 *------------------------------------------------------------------------**/

pub struct CalcEditor<'s> {
    state: &'s mut CalcEditorState,

    code_theme: &'s highlighter::CodeTheme,
}

impl<'s> CalcEditor<'s> {
    pub fn new(state: &'s mut CalcEditorState) -> Self {
        Self {
            state: state,
            code_theme: &highlighter::CodeTheme::DEFAULT,
        }
    }

    pub fn code_theme(&mut self, code_theme: &'s highlighter::CodeTheme) -> &mut Self {
        self.code_theme = code_theme;

        self
    }

    pub fn show(&mut self, ui: &mut egui::Ui) -> egui::Response {
        let buf_ref = self.state.calc_exp.clone();
        let mut buf = buf_ref.borrow_mut();

        // Trim changes buffer to know that was changed.
        buf.clear_changes();

        if self.state.clear_undoes {
            TextEdit::load_state(ui.ctx(), self.state.text_edit_id)
                .as_mut()
                .map(|s| {
                    s.clear_undoer();
                });
            self.state.clear_undoes = false;
        }

        let mut prefix = RichText::new(self.get_line_numbers());
        let mut suffix = RichText::new(self.get_results());

        if let Some(color) = self.code_theme.get_line_numbers_color() {
            prefix = prefix.color(color);
        }
        if let Some(color) = self.code_theme.get_results_color() {
            suffix = suffix.color(color);
        }

        if let Some(font_size) = self.code_theme.get_font_size() {
            prefix = prefix.font(FontId::monospace(font_size));
            suffix = suffix.font(FontId::monospace(font_size));
        }

        let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| {
            let mut layout_job = highlighter::highlight(ui.ctx(), buf.as_str(), self.code_theme);
            layout_job.wrap.max_width = wrap_width;
            ui.fonts_mut(|f| f.layout_job(layout_job))
        };

        let editor = egui::TextEdit::multiline(&mut *buf)
            .code_editor()
            .id(self.state.text_edit_id)
            .layouter(&mut layouter)
            .prefix(
                prefix
                    .atom_align(egui::Align2::LEFT_TOP)
                    // TODO: recheck x value, maybe calc it
                    .atom_size(vec2(30., 0.)),
            )
            .suffix(suffix.atom_align(egui::Align2::RIGHT_TOP));

        //
        // Push required events
        //

        if !self.state.editor_events.borrow().is_empty() {
            // Ensure text edit has focus (TextEdit ignores Event::Text / Event::Key without focus)
            ui.memory_mut(|mem| mem.request_focus(self.state.text_edit_id));

            ui.input_mut(|s| {
                s.events
                    .extend(self.state.editor_events.borrow_mut().drain(..));
            });
        }

        //
        // Preserve cursor state on right-click
        //

        // Load the current TextEdit state BEFORE .show(ui) runs
        let prev_cursor_range = TextEdit::load_state(ui.ctx(), self.state.text_edit_id)
            .and_then(|state| state.cursor.char_range());

        // Check if secondary (right) mouse button was pressed or clicked this frame
        let secondary_pressed = ui.input(|i| {
            i.pointer.button_pressed(egui::PointerButton::Secondary)
                || i.pointer.button_clicked(egui::PointerButton::Secondary)
        });

        let mut output = editor.show(ui);

        // If right-clicked on the TextEdit, restore the previous selection
        if secondary_pressed && output.response.hovered() {
            if let Some(range) = prev_cursor_range {
                output.state.cursor.set_char_range(Some(range));
                output.state.store(ui.ctx(), output.response.id);

                // save range for context menu actions
                let mut selection = self.state.selection.borrow_mut();
                *selection = Some(range);
            }
        }

        //
        // We need to take info which lines are wrapped in order to print empty lines on linenumbers atom.
        // As well as get cursor position in (Line number, Col number)
        //

        self.state.lines.clear();
        self.state.lines.push(1);

        self.state.selected_size = None;
        let mut cur_pos_left = if let Some(range) = output.cursor_range {
            let [start, end] = range.sorted_cursors();
            let len = end.index.0 - start.index.0;
            if len != 0 {
                self.state.selected_size = Some(len);
            };

            range.primary.index.0
        } else {
            0
        };

        // Line and Column of cursor with preservation across wrapped lines.
        let mut cur_row = 1_usize;
        let mut cur_col = 1_usize;
        let mut chars_in_current_paragraph = 0_usize;

        // Min and max coordinate of row with cursor
        let mut cur_row_y = (0., 0.);

        let galley = &output.galley;
        galley.rows.iter().for_each(|row| {
            // Calculate cursor position
            if cur_pos_left != 0 {
                let chars_in_row = row.char_count_including_newline().0;

                if chars_in_row <= cur_pos_left {
                    cur_pos_left -= chars_in_row;

                    if !row.ends_with_newline {
                        chars_in_current_paragraph += chars_in_row;
                    } else {
                        chars_in_current_paragraph = 0;
                        cur_row += 1;
                    }

                    if cur_pos_left == 0 {
                        cur_col += chars_in_current_paragraph;
                    }
                } else {
                    // cursor is here, so recall the position
                    cur_col += cur_pos_left + chars_in_current_paragraph;
                    cur_pos_left = 0;
                    cur_row_y = (row.min_y(), row.max_y());
                }
            } else if cur_row_y.1 == 0. {
                // if position of cursor is found but row tuple is still empty, when this line should be marked.
                cur_row_y = (row.min_y(), row.max_y());
            };

            // Count wrapped lines in order to correctly print lines numbers.
            if row.ends_with_newline {
                self.state.lines.push(1);
            } else {
                let Some(val) = self.state.lines.last_mut() else {
                    return;
                };
                *val += 1;
            }
        });

        self.state.cur_pos = (cur_row, cur_col);

        if output.response.has_focus() {
            // Draw line where cursor is located.
            ui.painter().rect_filled(
                Rect::from_min_max(
                    pos2(
                        output.response.rect.min.x,
                        output.galley_pos.y + cur_row_y.0,
                    ),
                    pos2(
                        output.response.rect.max.x,
                        output.galley_pos.y + cur_row_y.1,
                    ),
                ),
                0.0,
                self.code_theme.get_current_line_mark(),
            );
        }

        if !buf.changes.is_empty() {
            debug!("CalcEditor: changes in buffer: {:?}", buf.changes);
        }

        let resp = &output.response.response;

        // `self.state.calc_exp` is mutated in `self.attach_context_menu`, so drop ref here
        // in order to prevent panic on `borrow_mut`
        drop(buf);
        drop(buf_ref);

        resp.context_menu(|ui: &mut egui::Ui| {
            self.attach_context_menu(ui);
        });

        output.response.response
    }

    fn attach_context_menu(&mut self, ui: &mut egui::Ui) {
        let range = match *self.state.selection.borrow() {
            Some(range) => range,
            None => {
                warn!("Range is empty");
                return;
            }
        };

        let mut buf = self.state.calc_exp.borrow_mut();

        if ui.button("Cut").clicked() {
            let selected_text = range.slice_str(buf.as_str());
            ui.ctx().copy_text(selected_text.into());

            buf.delete_char_range(range.as_sorted_char_range());

            ui.close();
        }

        if ui.button("Copy").clicked() {
            let selected_text = range.slice_str(buf.as_str());
            ui.ctx().copy_text(selected_text.into());

            ui.close();
        }
        if ui.button("Paste").clicked() {
            let cb = Box::new({
                let push_events = self.state.editor_events.clone();
                move |text: String| {
                    push_events.borrow_mut().push(egui::Event::Paste(text));
                }
            });
            helpers::get_text_from_clipboard(cb);
            ui.close();
        }
    }

    fn get_line_numbers(&self) -> String {
        let mut lines_num_str = String::with_capacity(256);
        (self.state.lines)
            .iter()
            .enumerate()
            .for_each(|(n, lines)| {
                let _ = write!(lines_num_str, "{}\n", n + 1);
                for _ in 0..*lines - 1 {
                    let _ = write!(lines_num_str, "\n");
                }
            });

        lines_num_str
    }

    fn get_results(&self) -> String {
        // get max length of result line
        let max_str_len = self
            .state
            .results
            .iter()
            .filter_map(|e| e.as_deref())
            .map(|e| e.len())
            .max()
            .unwrap_or(0_usize);

        let mut results_str = String::with_capacity(256);
        (self.state.lines)
            .iter()
            .enumerate()
            .for_each(|(n, lines)| {
                let res = self.state.results.get(n);
                match res {
                    Some(Some(res)) => {
                        _ = write!(results_str, "{:>1$}\n", res, max_str_len);
                    }
                    Some(&None) | None => {
                        _ = write!(results_str, "\n");
                    }
                }

                for _ in 0..*lines - 1 {
                    let _ = write!(results_str, "\n");
                }
            });

        results_str
    }
}

impl<'s> egui::Widget for CalcEditor<'s> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        self.show(ui)
    }
}
