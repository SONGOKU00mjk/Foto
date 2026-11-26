// SPDX-License-Identifier: GPL-3.0-only
//! Application and wallpaper catalogs.

pub mod desktop;
pub mod exec;
pub mod icons;
pub mod images;

pub use desktop::AppEntry;
pub use images::{ImageEntry, scan};
