//! Darwin adapters for Arke's original shell and platform facades.
use super::unix::drag_out;
mod shell;
pub(crate) mod sys;
pub(crate) use super::unix::{file_ops, http};
pub(crate) use super::unported::{SharedTexture, VirtualDrop, takeover, tray};
pub(crate) use shell::SystemShell;
