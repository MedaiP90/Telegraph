// SPDX-License-Identifier: GPL-3.0-or-later

//! Draws a QR matrix as a black on white texture, also in the dark style.

use gtk::prelude::*;
use gtk::{gdk, glib};
use telegraph_core::QrMatrix;

/// Light border around the code, in modules. The QR standard requires 4.
const QUIET_ZONE: usize = 4;

/// Largest side of the picture in pixels. It fits a window that is 360 px wide.
const MAX_SIDE: usize = 264;

const DARK: u8 = 0x00;
const LIGHT: u8 = 0xff;

/// Returns the texture of the code.
// ponytail: the texture has a fixed size, so a high DPI screen smooths the module edges.
// Draw the modules in a widget snapshot if scanners have problems.
pub fn qr_texture(matrix: &QrMatrix) -> gdk::Texture {
    let (pixels, side) = gray_pixels(matrix);
    let width = i32::try_from(side).expect("internal error: a QR code is small");
    gdk::MemoryTexture::new(
        width,
        width,
        gdk::MemoryFormat::G8,
        &glib::Bytes::from_owned(pixels),
        side,
    )
    .upcast()
}

/// Returns one gray byte for each pixel, row by row, and the side of the square.
///
/// Each module has the same whole number of pixels, so that all modules stay sharp.
fn gray_pixels(matrix: &QrMatrix) -> (Vec<u8>, usize) {
    let modules = matrix.width() + 2 * QUIET_ZONE;
    let scale = (MAX_SIDE / modules).max(1);
    let side = modules * scale;
    // A position in the quiet zone wraps to a large value, which is outside the matrix.
    let module = |pixel: usize| (pixel / scale).wrapping_sub(QUIET_ZONE);
    let pixels = (0..side * side)
        .map(|index| {
            let dark = matrix.is_dark(module(index % side), module(index / side));
            if dark { DARK } else { LIGHT }
        })
        .collect();
    (pixels, side)
}

#[cfg(test)]
mod tests {
    use telegraph_core::qr_matrix;

    use super::*;

    #[test]
    fn gray_pixels_scales_the_code_inside_a_quiet_zone() {
        let matrix = qr_matrix("tg://login?token=test").expect("a short link fits");
        let (pixels, side) = gray_pixels(&matrix);
        let scale = side / (matrix.width() + 2 * QUIET_ZONE);
        let border = QUIET_ZONE * scale;
        let pixel = |x: usize, y: usize| pixels[y * side + x];
        assert!(side <= MAX_SIDE, "side {side} is too large");
        assert_eq!(pixels.len(), side * side);
        assert_eq!(pixel(border - 1, border - 1), LIGHT);
        // The top left module of a finder pattern is dark.
        assert_eq!(pixel(border, border), DARK);
        assert_eq!(pixel(border + scale - 1, border + scale - 1), DARK);
        assert_eq!(pixel(side - 1, side - 1), LIGHT);
    }
}
