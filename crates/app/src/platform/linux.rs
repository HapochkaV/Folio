//! Linux's glue: what is ported so far ([`shell`], [`sys`]), over the stand-ins of
//! `unported.rs` for everything else, under the same names. As more is ported, the stand-ins
//! taken from there give way to modules of Linux's own.

mod admin;
mod clipboard;
use super::unix::drag_out;
pub(crate) use super::unix::file_ops;
pub(crate) use super::unix::http;
mod icons;
mod instance;
pub(crate) mod shell;
pub(crate) mod sys;
pub(crate) mod takeover;
mod trash;
pub(crate) mod tray;
mod video;

pub(crate) use super::unported::VirtualDrop;
pub(crate) use shell::SystemShell;
pub(crate) use video::SharedTexture;
