// SPDX-License-Identifier: GPL-3.0-or-later

//! The login flow: one page for each authorization step.

mod code_page;
mod country_dialog;
mod email_code_page;
mod email_page;
mod entry;
mod loading_page;
mod login_view;
mod next_button;
mod password_page;
mod password_recovery_dialog;
mod phone_page;
// Temporary: tasks M1-07 and M1-08 replace it with the real pages.
mod placeholder_page;
mod request;
mod routing;

pub use login_view::TelegraphLoginView;
