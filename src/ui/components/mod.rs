//! Stateless, reusable building blocks. Each reads colours from [`Theme`]
//! and takes plain data + click handlers, so they can be used in any view.
//!
//! [`Theme`]: crate::ui::theme::Theme

pub mod button;
pub mod list_row;
pub mod nav_item;
pub mod panel;
pub mod sidebar;

use gpui_kit::{App, ClickEvent, Window};

pub type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
