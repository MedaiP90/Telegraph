// SPDX-License-Identifier: GPL-3.0-or-later

//! The login flow: one page for each authorization step.

mod loading_page;
mod login_view;
// Temporary: tasks M1-03 to M1-08 replace it with the real pages.
mod placeholder_page;
mod routing;

pub use login_view::TelegraphLoginView;
