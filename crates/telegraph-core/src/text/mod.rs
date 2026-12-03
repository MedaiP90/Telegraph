// SPDX-License-Identifier: GPL-3.0-or-later

//! The conversion of a `TDLib` formatted text to blocks and Pango markup.

mod blocks;
mod entities;
mod markup;

pub use blocks::{Block, Link, Span, Style, plain_text, to_blocks};
pub use markup::{LinkRange, to_pango_markup};
