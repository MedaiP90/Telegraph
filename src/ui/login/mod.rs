// SPDX-License-Identifier: GPL-3.0-or-later

//! The login flow: one page for each authorization step.

mod code_page;
mod country_dialog;
mod loading_page;
mod login_view;
mod next_button;
mod phone_page;
// Temporary: tasks M1-05 to M1-08 replace it with the real pages.
mod placeholder_page;
mod routing;

pub use login_view::TelegraphLoginView;
