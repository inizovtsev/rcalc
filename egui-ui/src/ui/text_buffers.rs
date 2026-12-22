use std::{fmt::Display, str::FromStr};

const HELP_TEXT: &'static str = r"#
# Some examples of using calculator below
#

# Calc price of heating food with microwave. 5 bellow is a price per kWh.
800W * 3min * (5/kWh)
";

const DEFAULT_INITIAL_TEXT: &'static str = "# Input calc expression here\n";

pub type UserBufferId = u32;

/**------------------------------------------------------------------------
 *                    Data State for serialization
 *------------------------------------------------------------------------**/

/// State object which will be used for data serialization
#[derive(serde::Deserialize, serde::Serialize)]
pub struct BuffersDataState {
    pub current_buffer: BufferId,
    pub default: String,
    pub user_buffers: Vec<(UserBufferId, String, String)>,
}

#[derive(PartialEq, Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
pub enum BufferId {
    Default,
    Help,
    User(UserBufferId),
}

impl FromStr for BufferId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "default" {
            return Ok(BufferId::Default);
        } else if s == "help" {
            return Ok(BufferId::Help);
        } else if s.starts_with("user(") && s.ends_with(")") {
            let s = &s[5..s.len() - 1];
            let idx: UserBufferId = s
                .parse()
                .map_err(|e: std::num::ParseIntError| e.to_string())?;
            return Ok(BufferId::User(idx));
        };

        Err("Wrong data".into())
    }
}

impl Display for BufferId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BufferId::Default => f.write_str("default"),
            BufferId::Help => f.write_str("help"),
            BufferId::User(idx) => write!(f, "user({})", *idx),
        }
    }
}

/**------------------------------------------------------------------------
 *                           TextBuffersData
 *------------------------------------------------------------------------**/

pub struct TextBuffersData {
    // internal id, name, value
    user_buffers: Vec<(UserBufferId, String, String)>,
    default: String,

    current_user_idx: usize,
    current_id: BufferId,

    max_user_id: UserBufferId,
}

impl TextBuffersData {
    pub fn from_data_state(state: Option<BuffersDataState>) -> Self {
        match state {
            Some(s) => {
                let mut res = Self::new(s.default, s.user_buffers);
                if let Some(idx) = res.get_user_buf_index(s.current_buffer) {
                    res.current_id = s.current_buffer;
                    res.current_user_idx = idx;
                };
                res
            }
            None => Self::empty(),
        }
    }

    fn empty() -> Self {
        Self {
            user_buffers: Default::default(),
            default: DEFAULT_INITIAL_TEXT.into(),
            current_user_idx: Default::default(),
            current_id: BufferId::Default,
            max_user_id: 0,
        }
    }

    fn new(default: impl Into<String>, user_buffers: Vec<(UserBufferId, String, String)>) -> Self {
        let max_user_id = user_buffers.iter().map(|e| e.0).max().unwrap_or(0);

        Self {
            default: default.into(),
            user_buffers,
            current_user_idx: Default::default(),
            current_id: BufferId::Default,
            max_user_id,
        }
    }

    pub fn has_user_buffers(&self) -> bool {
        !self.user_buffers.is_empty()
    }

    fn get_user_buf_index(&self, buffer: BufferId) -> Option<usize> {
        if let BufferId::User(id) = buffer {
            for (idx, (buf_id, _, _)) in self.user_buffers.iter().enumerate() {
                if *buf_id == id {
                    return Some(idx);
                }
            }
        };

        None
    }

    pub fn create_new_buffer(&mut self, name: impl Into<String>) -> BufferId {
        self.max_user_id += 1;
        self.user_buffers
            .push((self.max_user_id as UserBufferId, name.into(), "".into()));

        BufferId::User(self.max_user_id as UserBufferId)
    }

    /// Returns `true` if buffer was changed
    pub fn change_active_buffer(&mut self, buffer: BufferId) -> bool {
        if buffer == self.current_id {
            return false;
        }

        if matches!(buffer, BufferId::Default | BufferId::Help) {
            self.current_id = buffer;
            return true;
        };

        let Some(buffer_idx) = self.get_user_buf_index(buffer) else {
            return false;
        };

        self.current_id = buffer;
        self.current_user_idx = buffer_idx;

        true
    }

    pub fn rename_buffer(&mut self, buffer: BufferId, new_name: impl Into<String>) -> bool {
        if matches!(buffer, BufferId::Default | BufferId::Help) {
            return false;
        };

        let Some(buffer_idx) = self.get_user_buf_index(buffer) else {
            return false;
        };

        self.user_buffers[buffer_idx].1 = new_name.into();

        true
    }

    pub fn is_current_buffer(&self, buffer: BufferId) -> bool {
        self.current_id == buffer
    }

    /// Returns `true` if buffer has been deleted
    pub fn delete_buffer(&mut self, buffer: BufferId) -> bool {
        if matches!(buffer, BufferId::Default | BufferId::Help) {
            return false;
        };

        let Some(deleted_buffer_idx) = self.get_user_buf_index(buffer) else {
            return false;
        };

        self.user_buffers.remove(deleted_buffer_idx);

        if self.user_buffers.len() == 0 {
            self.current_id = BufferId::Default;
        } else {
            let mut user_idx = self.current_user_idx;
            if deleted_buffer_idx < user_idx {
                user_idx -= 1;
            }

            let new_current_user_idx = user_idx.min(self.user_buffers.len() - 1);

            self.current_user_idx = new_current_user_idx;
            self.current_id = BufferId::User(self.user_buffers[new_current_user_idx].0)
        }

        true
    }

    pub fn set_current_buf_data(&mut self, data: impl Into<String>) {
        match self.current_id {
            BufferId::Default => {
                self.default = data.into();
            }
            BufferId::Help => {}
            BufferId::User(_) => {
                self.user_buffers[self.current_user_idx].2 = data.into();
            }
        }
    }

    pub fn get_current_buf_data(&self) -> &str {
        match self.current_id {
            BufferId::Default => &self.default,
            BufferId::Help => HELP_TEXT,
            BufferId::User(_) => &self.user_buffers[self.current_user_idx].2,
        }
    }

    pub fn user_buffers_names_iter(&self) -> impl Iterator<Item = (BufferId, &String, bool)> {
        self.user_buffers.iter().map(|(idx, name, _)| {
            let buf_id = BufferId::User(*idx as UserBufferId);
            (buf_id, name, self.current_id == buf_id)
        })
    }

    pub fn current_buffer_name(&self) -> &str {
        match self.current_id {
            BufferId::Default => "Default",
            BufferId::Help => "Help",
            BufferId::User(_) => &self.user_buffers[self.current_user_idx].1,
        }
    }

    pub fn get_buffer_name(&self, buffer: BufferId) -> Option<&str> {
        match buffer {
            BufferId::Default => Some("Default"),
            BufferId::Help => Some("Help"),
            BufferId::User(_) => {
                if let Some(idx) = self.get_user_buf_index(buffer) {
                    Some(&self.user_buffers[idx].1)
                } else {
                    None
                }
            }
        }
    }

    pub fn get_current_state(&self) -> BuffersDataState {
        BuffersDataState {
            current_buffer: self.current_id,
            default: self.default.clone(),
            user_buffers: self.user_buffers.clone(),
        }
    }
}

#[cfg(test)]
impl TextBuffersData {
    pub fn default_test_data(&self) -> &String {
        &self.default
    }

    pub fn user_buffers_test_data(&self) -> &Vec<(u32, String, String)> {
        &self.user_buffers
    }

    pub fn user_buffer_names_test_data(&self) -> Vec<&str> {
        self.user_buffers.iter().map(|e| e.1.as_str()).collect()
    }

    pub fn user_buffer_values_test_data(&self) -> Vec<&str> {
        self.user_buffers.iter().map(|e| e.2.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_data(arr: &[&str]) -> TextBuffersData {
        let mut buf = TextBuffersData::new("", vec![]);

        buf.set_current_buf_data("# default");

        for n in arr {
            let idx = buf.create_new_buffer(*n);
            buf.change_active_buffer(idx);
            let data = format!("# {n}");
            buf.set_current_buf_data(&data);
        }

        buf.change_active_buffer(BufferId::Default);

        buf
    }

    #[test]
    fn test_create_buf() {
        let buffers = make_test_data(&["A", "B", "C"]);
        let data = buffers.user_buffers_test_data();

        assert_eq!("# default", buffers.default_test_data());

        assert_eq!(3, data.len());

        assert_eq!(vec!["A", "B", "C"], buffers.user_buffer_names_test_data());
        assert_eq!(
            vec!["# A", "# B", "# C"],
            buffers.user_buffer_values_test_data()
        );
    }

    #[test]
    fn test_delete_buffers() {
        let mut buffers = make_test_data(&["A", "B", "C"]);

        let internal_user_buf = buffers.user_buffers_test_data();
        let buffer_a_id = BufferId::User(internal_user_buf[0].0 as u32);
        let buffer_b_id = BufferId::User(internal_user_buf[1].0 as u32);
        let buffer_c_id = BufferId::User(internal_user_buf[2].0 as u32);

        assert!(buffers.change_active_buffer(buffer_a_id));

        // Delete buffer A
        assert!(buffers.delete_buffer(buffer_a_id));
        assert_eq!("# B", buffers.get_current_buf_data());
        assert_eq!(vec!["B", "C"], buffers.user_buffer_names_test_data());
        assert_eq!(vec!["# B", "# C"], buffers.user_buffer_values_test_data());

        // Try to delete buffer A second time with no effect
        assert!(!buffers.delete_buffer(buffer_a_id));
        assert_eq!("# B", buffers.get_current_buf_data());
        assert_eq!(vec!["B", "C"], buffers.user_buffer_names_test_data());
        assert_eq!(vec!["# B", "# C"], buffers.user_buffer_values_test_data());

        assert!(buffers.change_active_buffer(buffer_c_id));

        // Delete buffer B
        assert!(buffers.delete_buffer(buffer_b_id));
        assert_eq!("# C", buffers.get_current_buf_data());
        assert_eq!(vec!["C"], buffers.user_buffer_names_test_data());
        assert_eq!(vec!["# C"], buffers.user_buffer_values_test_data());

        // Delete buffer C
        assert!(buffers.delete_buffer(buffer_c_id));
        assert_eq!("# default", buffers.get_current_buf_data());
        assert_eq!(vec![] as Vec<&str>, buffers.user_buffer_names_test_data());
        assert_eq!(vec![] as Vec<&str>, buffers.user_buffer_values_test_data());
    }

    #[test]
    fn test_delete_buffers_2() {
        let mut buffers = make_test_data(&["A", "B", "C"]);

        let internal_user_buf = buffers.user_buffers_test_data();
        let buffer_a_id = BufferId::User(internal_user_buf[0].0 as u32);
        let buffer_b_id = BufferId::User(internal_user_buf[1].0 as u32);
        let buffer_c_id = BufferId::User(internal_user_buf[2].0 as u32);

        // Set active buffer B
        assert!(buffers.change_active_buffer(buffer_b_id));

        // Delete buffer A
        assert!(buffers.delete_buffer(buffer_a_id));
        assert_eq!("# B", buffers.get_current_buf_data());
        assert_eq!(vec!["B", "C"], buffers.user_buffer_names_test_data());
        assert_eq!(vec!["# B", "# C"], buffers.user_buffer_values_test_data());

        // Try to delete buffer A second time with no effect
        assert!(!buffers.delete_buffer(buffer_a_id));
        assert_eq!("# B", buffers.get_current_buf_data());
        assert_eq!(vec!["B", "C"], buffers.user_buffer_names_test_data());
        assert_eq!(vec!["# B", "# C"], buffers.user_buffer_values_test_data());

        // Delete buffer B
        assert!(buffers.delete_buffer(buffer_b_id));
        assert_eq!("# C", buffers.get_current_buf_data());
        assert_eq!(vec!["C"], buffers.user_buffer_names_test_data());
        assert_eq!(vec!["# C"], buffers.user_buffer_values_test_data());

        // Delete buffer C
        assert!(buffers.delete_buffer(buffer_c_id));
        assert_eq!("# default", buffers.get_current_buf_data());
        assert_eq!(vec![] as Vec<&str>, buffers.user_buffer_names_test_data());
        assert_eq!(vec![] as Vec<&str>, buffers.user_buffer_values_test_data());
    }

    #[test]
    fn test_parse_buffer_id() {
        assert_eq!(Ok(BufferId::Default), "default".parse::<BufferId>());
        assert_eq!(Ok(BufferId::Help), "help".parse::<BufferId>());
        assert_eq!(Ok(BufferId::User(123)), "user(123)".parse::<BufferId>());

        assert_eq!(Err("Wrong data".into()), "foobar".parse::<BufferId>());
        assert_eq!(Err("Wrong data".into()), " user(123)".parse::<BufferId>());

        assert_eq!(
            Err("invalid digit found in string".into()),
            "user( 123)".parse::<BufferId>()
        );
        assert_eq!(
            Err("invalid digit found in string".into()),
            "user(foobar)".parse::<BufferId>()
        );
    }
}
