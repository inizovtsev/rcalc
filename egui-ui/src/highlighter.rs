#![allow(unused)]

use egui::{Color32, Role::Code, TextFormat, TextStyle, text::LayoutJob};

fn slice_text(s: &str, start: usize, end: usize) -> &str {
    let (_, sl) = s.split_at(start);
    let (sl, _) = sl.split_at(end - start);
    sl
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum HighlightType {
    Comment,
    Common,
}

impl HighlightType {
    // TODO: use std::mem::variant_count::<Type>() in future.
    const SIZE: usize = 2;
}

#[derive(PartialEq, Hash, Debug, Clone, Copy)]
pub struct CodeTheme {
    formats: [Color32; HighlightType::SIZE],

    current_line_mark: Color32,

    line_numbers_color: Option<Color32>,
    results_color: Option<Color32>,

    // Multiplied by 100, so 14 will be 1400
    font_size: Option<u32>,
}

impl CodeTheme {
    // TODO: add support LCH/OKLCH (<https://oklch.com/>)

    const fn empty() -> Self {
        Self {
            formats: [Color32::GRAY; 2],
            current_line_mark: Color32::GRAY,
            line_numbers_color: None,
            results_color: None,
            font_size: None,
        }
    }

    pub const NUMI_DARK: Self = Self {
        formats: [
            // Comment
            Color32::from_rgb(98, 98, 107),
            // Common
            Color32::from_rgb(226, 231, 233),
        ],
        current_line_mark: Color32::from_rgba_unmultiplied_const(255, 255, 255, 18),
        line_numbers_color: Some(Color32::from_rgb(141, 211, 45)),
        results_color: Some(Color32::from_rgb(141, 211, 45)),
        font_size: Some(1400),
        ..Self::empty()
    };

    pub const NUMI_LIGHT: Self = Self {
        formats: [
            // Comment
            Color32::from_rgb(20, 103, 137), // or use 219, 219, 226
            // Common
            Color32::from_rgb(103, 123, 142),
        ],
        current_line_mark: Color32::from_rgba_unmultiplied_const(0, 0, 0, 18),
        font_size: Some(1400),
        ..Self::empty()
    };

    pub const DEFAULT: Self = Self::NUMI_DARK;

    pub fn get_color(&self, tp: HighlightType) -> Color32 {
        self.formats[tp as usize]
    }

    pub fn get_font_size(&self) -> Option<f32> {
        self.font_size.map(|v| v as f32 / 100.)
    }

    pub fn set_font_size(&mut self, val: f32) {
        self.font_size = Some((val * 100.).ceil() as u32)
    }

    pub fn get_line_numbers_color(&self) -> Option<Color32> {
        self.line_numbers_color
    }

    pub fn get_results_color(&self) -> Option<Color32> {
        self.results_color
    }

    pub fn get_current_line_mark(&self) -> Color32 {
        self.current_line_mark
    }
}

type Result = (HighlightType, (usize, usize));

struct HighlighterIter<'h> {
    text_left: &'h str,

    is_comment: bool,
    block_starts_abs: usize, // position in the original text
}

impl<'h> HighlighterIter<'h> {
    pub fn new(text: &'h str) -> Self {
        Self {
            text_left: text,
            is_comment: false,
            block_starts_abs: 0,
        }
    }
}

impl<'h> Iterator for HighlighterIter<'h> {
    type Item = Result;

    fn next(&mut self) -> Option<Self::Item> {
        let mut res = None;
        if self.text_left.is_empty() {
            return res;
        }

        for (pos_cur, c) in self.text_left.char_indices() {
            let pos_abs = self.block_starts_abs + pos_cur;

            if c == '#' && !self.is_comment {
                self.is_comment = true;
                res = Some((HighlightType::Common, (self.block_starts_abs, pos_abs)));
            } else if c == '\n' && self.is_comment {
                self.is_comment = false;
                res = Some((HighlightType::Comment, (self.block_starts_abs, pos_abs)));
            }

            if res.is_some() {
                self.block_starts_abs = pos_abs;
                self.text_left = self.text_left.split_at(pos_cur).1;
                return res;
            }
        }

        res = Some((
            if self.is_comment {
                HighlightType::Comment
            } else {
                HighlightType::Common
            },
            (
                self.block_starts_abs,
                self.text_left.len() + self.block_starts_abs,
            ),
        ));

        self.text_left = "";

        res
    }
}

#[derive(Default)]
struct Highlighter;

impl Highlighter {
    fn highlight_impl(text: &str, style: &egui::Style, theme: &CodeTheme) -> LayoutJob {
        // see <https://docs.rs/egui_extras/latest/src/egui_extras/syntax_highlighting.rs.html#682>

        // let theme = &CodeTheme::NUMI_LIGHT;

        let mut job = LayoutJob::default();

        let mut font_id = style
            .override_font_id
            .clone()
            .unwrap_or_else(|| TextStyle::Monospace.resolve(style));

        if let Some(size) = theme.get_font_size() {
            font_id.size = size;
        }

        let common_text =
            TextFormat::simple(font_id.clone(), theme.get_color(HighlightType::Common));
        let mut comment_text =
            TextFormat::simple(font_id.clone(), theme.get_color(HighlightType::Comment));

        // TODO: move to code theme / style
        comment_text.italics = true;

        let mut iter = HighlighterIter::new(text);

        for (tp, (start, end)) in iter {
            let fmt = match tp {
                HighlightType::Comment => &comment_text,
                HighlightType::Common => &common_text,
            };
            job.append(slice_text(text, start, end), 0.0, fmt.clone());
        }

        job
    }
}

impl<'t> egui::cache::ComputerMut<(&str, &CodeTheme), LayoutJob> for Highlighter {
    fn compute(&mut self, key: (&str, &CodeTheme)) -> LayoutJob {
        let (text, theme) = key;
        let style = egui::Style::default();

        Self::highlight_impl(text, &style, theme)
    }
}

pub fn highlight(ctx: &egui::Context, text: &str, theme: &CodeTheme) -> LayoutJob {
    ctx.memory_mut(|mem| {
        mem.caches
            .cache::<egui::cache::FrameCache<LayoutJob, Highlighter>>()
            .get((text, theme))
            .clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEXT1: &'static str = "Just a regular line # comment

# another comment
## yet another comment

one
two
three
";

    #[test]
    fn test_split_comments() {
        let text = TEXT1;

        let mut iter = HighlighterIter::new(text);

        let res: Vec<_> = iter
            .map(|e| (slice_text(text, e.1.0, e.1.1), e.0))
            .collect();

        assert_eq!(7, res.len());

        assert_eq!(
            vec![
                ("Just a regular line ", HighlightType::Common),
                ("# comment", HighlightType::Comment),
                ("\n\n", HighlightType::Common),
                ("# another comment", HighlightType::Comment),
                ("\n", HighlightType::Common),
                ("## yet another comment", HighlightType::Comment),
                ("\n\none\ntwo\nthree\n", HighlightType::Common),
            ],
            res
        );
    }
}
