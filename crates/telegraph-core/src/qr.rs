// SPDX-License-Identifier: GPL-3.0-or-later

//! The module matrix of a QR code.

use qrcode::{Color, QrCode};

/// Square grid of the modules of a QR code, without the quiet zone.
// No `Debug`: the modules hold the login link, which gives access to the account.
#[derive(Clone, Eq, PartialEq)]
pub struct QrMatrix {
    width: usize,
    /// Row by row. `true` is a dark module.
    modules: Vec<bool>,
}

impl QrMatrix {
    /// Returns the number of modules on each side.
    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }

    /// Tells if the module at the column `x` and the row `y` is dark.
    ///
    /// A position outside the matrix is light, as the quiet zone is.
    #[must_use]
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.width && self.modules[y * self.width + x]
    }
}

/// Encodes the link as a QR code. `None` if the link is too long for a QR code.
#[must_use]
pub fn qr_matrix(link: &str) -> Option<QrMatrix> {
    let code = QrCode::new(link).ok()?;
    Some(QrMatrix {
        width: code.width(),
        modules: code
            .to_colors()
            .into_iter()
            .map(|color| color == Color::Dark)
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Same shape as a login link of `TDLib`.
    const LINK: &str = "tg://login?token=AQIDBAUGBwgJCgsMDQ4PEBESExQVFhcYGRobHB0eHyA";

    /// Side of a finder pattern, in modules.
    const FINDER_SIZE: usize = 7;

    /// A finder pattern is a dark ring, a light ring, and a dark 3 × 3 center.
    fn is_finder_pattern(matrix: &QrMatrix, left: usize, top: usize) -> bool {
        (0..FINDER_SIZE).all(|y| {
            (0..FINDER_SIZE).all(|x| {
                let ring = x.abs_diff(3).max(y.abs_diff(3));
                matrix.is_dark(left + x, top + y) == (ring != 2)
            })
        })
    }

    #[test]
    fn qr_matrix_of_a_login_link_has_version_4_and_three_finder_patterns() {
        let matrix = qr_matrix(LINK).unwrap();
        assert_eq!(matrix.width(), 33);
        let far = matrix.width() - FINDER_SIZE;
        for (left, top) in [(0, 0), (far, 0), (0, far)] {
            assert!(
                is_finder_pattern(&matrix, left, top),
                "no finder pattern at {left}, {top}"
            );
        }
    }

    #[test]
    fn is_dark_is_false_outside_the_matrix() {
        let matrix = qr_matrix(LINK).unwrap();
        assert!(!matrix.is_dark(matrix.width(), 0));
        assert!(!matrix.is_dark(0, matrix.width()));
    }

    #[test]
    fn qr_matrix_returns_none_for_a_too_long_link() {
        assert!(qr_matrix(&"a".repeat(4000)).is_none());
    }
}
