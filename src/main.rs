// SPDX-License-Identifier: GPL-3.0-or-later

//! Telegraph application entry point (placeholder until the app shell exists).

use glib::ExitCode;

#[expect(dead_code, reason = "the app shell uses these constants from M0-03")]
mod config;

fn main() -> ExitCode {
    ExitCode::SUCCESS
}
