//! Desktop editor patterns built on GPUI Kit. Applications own commands, documents
//! and persistence. Install [`theme::install`] after GPUI Kit initialization, or
//! use the active component theme unchanged.

pub mod chrome;
mod icon_button;
pub mod motion;
mod number;
mod options;
mod panel;
mod segments;
mod tabs;
pub mod theme;
mod workspace;

pub use chrome::Density;
pub use gpui_kit as kit;
#[cfg(target_os = "windows")]
pub use icon_button::sync_system_preference;
pub use icon_button::{IconButton, IconMotion};
pub use number::{NumberEdit, NumberSpec, NumericField};
pub use options::{OptionsPopup, PopupOption};
pub use panel::{CollapsiblePanel, Panel, PanelTitleBuilder};
pub use segments::{Segments, scrolling_segments};
pub use tabs::{DockStyle, DockTab, TabbedWorkspace};
pub use workspace::{Pane, Workspace};
