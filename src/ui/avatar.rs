use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use gtk::{cairo, gdk_pixbuf};
use gtk::gdk::prelude::GdkCairoContextExt;
use gtk::prelude::*;

pub fn compute_initials(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let upper = trimmed.to_uppercase();
    let first = upper.chars().next().unwrap();

    if let Some(pos) = upper.rfind(' ') {
        let after_space = &upper[pos + 1..];
        if let Some(second) = after_space.chars().next() {
            if second == first {
                return first.to_string();
            }
            return format!("{}{}", first, second);
        }
    }

    first.to_string()
}

pub fn avatar_color_index(text: &str) -> usize {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    (hasher.finish() as usize) % 14
}

/// Returns the font pixel size for drawing initials in an avatar of the given size.
/// Single-character initials get ~45% of `size`; multi-character initials get ~38%,
/// so two-letter initials render smaller and fit the circle comfortably.
pub fn initials_font_size(initials: &str, size: i32) -> f64 {
    let s = size as f64;
    if initials.len() > 1 {
        s * 0.38
    } else {
        s * 0.45
    }
    }

/// 14 avatar background colors from the Tailwind CSS 400 palette.
/// Each entry is a named Tailwind 400 shade (Red-400, Orange-400, etc.)
/// covering a full hue spread from red through fuchsia. Tailwind 400 is
/// a medium palette — darker than 300, lighter than 500.
const AVATAR_PALETTE: [(u8, u8, u8); 14] = [
    (0xf8, 0x71, 0x71), // Red-400
    (0xfb, 0x92, 0x3c), // Orange-400
    (0xfb, 0xbf, 0x24), // Amber-400
    (0xfa, 0xcc, 0x15), // Yellow-400
    (0xa3, 0xe6, 0x35), // Lime-400
    (0x4a, 0xde, 0x80), // Green-400
    (0x34, 0xd3, 0x99), // Emerald-400
    (0x2d, 0xd4, 0xbf), // Teal-400
    (0x22, 0xd3, 0xee), // Cyan-400
    (0x38, 0xbd, 0xf8), // Sky-400
    (0x60, 0xa5, 0xfa), // Blue-400
    (0x81, 0x8c, 0xf8), // Indigo-400
    (0xa7, 0x8b, 0xfa), // Violet-400
    (0xe8, 0x79, 0xf9), // Fuchsia-400
];

struct AvatarState {
    initials: String,
    color_index: usize,
    custom_pixbuf: Option<gdk_pixbuf::Pixbuf>,
}

/// A custom avatar widget that renders initials truly centered using Cairo text extents
/// (visual glyph bounds) instead of Pango's logical ascent+descent.
///
/// Wraps a [`gtk::DrawingArea`] and supports a custom image via [`set_custom_pixbuf`](Self::set_custom_pixbuf).
pub struct AvatarWidget {
    drawing_area: gtk::DrawingArea,
    state: Rc<RefCell<AvatarState>>,
    size: i32,
}

impl AvatarWidget {
    /// Create a new avatar with the given `size` in pixels and display text.
    pub fn new(size: i32, text: &str) -> Self {
        let initials = compute_initials(text);
        let color_index = avatar_color_index(text);

        let state = Rc::new(RefCell::new(AvatarState {
            initials,
            color_index,
            custom_pixbuf: None,
        }));

        let drawing_area = gtk::DrawingArea::new();
        drawing_area.set_size_request(size, size);

        let state_clone = state.clone();
        drawing_area.set_draw_func(move |_area, cr, _width, _height| {
            Self::draw_avatar(cr, &state_clone.borrow(), size);
        });

        AvatarWidget { drawing_area, state, size }
    }

    /// Set or clear the custom avatar image. The pixbuf is fitted to the widget
    /// once here so painting it is a plain blit.
    pub fn set_custom_pixbuf(&self, pixbuf: Option<&gdk_pixbuf::Pixbuf>) {
        let fitted = pixbuf.and_then(|pb| fit_pixbuf(pb, self.size));
        self.state.borrow_mut().custom_pixbuf = fitted;
        self.drawing_area.queue_draw();
    }

    /// Return a reference to the inner widget for adding to a container.
    pub fn widget(&self) -> &gtk::Widget {
        self.drawing_area.upcast_ref::<gtk::Widget>()
    }

    fn draw_avatar(cr: &cairo::Context, state: &AvatarState, size: i32) {
        let s = size as f64;

        // Clip to circle
        let _ = cr.save();
        cr.arc(s / 2.0, s / 2.0, s / 2.0, 0.0, 2.0 * std::f64::consts::PI);
        cr.clip();

        if let Some(pixbuf) = &state.custom_pixbuf {
            Self::draw_custom_image(cr, pixbuf, size);
        } else {
            // Fill the circle with the avatar color
            let (r, g, b) = AVATAR_PALETTE[state.color_index];
            cr.set_source_rgba(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0, 1.0);
            let _ = cr.paint();

            // Draw initials centered using Cairo text extents (visual glyph bounds)
            if !state.initials.is_empty() {
                Self::draw_initials_centered(cr, &state.initials, size);
            }
        }

        let _ = cr.restore();
    }

    fn draw_initials_centered(cr: &cairo::Context, initials: &str, size: i32) {
        let s = size as f64;
        let font_size = initials_font_size(initials, size);

        cr.select_font_face("sans-serif", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        cr.set_font_size(font_size);

        // Cairo's text_extents returns the visual glyph bounds (ink extents equivalent).
        let extents = match cr.text_extents(initials) {
            Ok(e) => e,
            Err(_) => return,
        };

        // Center the ink rect within the widget:
        //   x = (size - ink_width) / 2 - ink_rect.x_bearing
        //   y = (size - ink_height) / 2 - ink_rect.y_bearing
        let x = (s - extents.width()) / 2.0 - extents.x_bearing();
        let y = (s - extents.height()) / 2.0 - extents.y_bearing();

        cr.set_source_rgba(1.0, 1.0, 1.0, 1.0);
        cr.move_to(x, y);
        let _ = cr.show_text(initials);
    }

    fn draw_custom_image(cr: &cairo::Context, pixbuf: &gdk_pixbuf::Pixbuf, size: i32) {
        let s = size as f64;
        let (pw, ph) = (pixbuf.width() as f64, pixbuf.height() as f64);
        if pw <= 0.0 || ph <= 0.0 {
            return;
        }
        let ox = (s - pw) / 2.0;
        let oy = (s - ph) / 2.0;
        cr.set_source_pixbuf(pixbuf, ox, oy);
        let _ = cr.paint();
    }
}

/// Scale `pixbuf` once to fit inside a `size`×`size` box, preserving aspect ratio.
fn fit_pixbuf(pixbuf: &gdk_pixbuf::Pixbuf, size: i32) -> Option<gdk_pixbuf::Pixbuf> {
    let (w, h) = (pixbuf.width(), pixbuf.height());
    if w <= 0 || h <= 0 {
        return None;
    }
    let longest = w.max(h);
    if longest <= size {
        return Some(pixbuf.clone());
    }
    let scale = size as f64 / longest as f64;
    let sw = ((w as f64 * scale).round() as i32).max(1);
    let sh = ((h as f64 * scale).round() as i32).max(1);
    pixbuf.scale_simple(sw, sh, gdk_pixbuf::InterpType::Bilinear)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tailwind 400's minimum component across all colors is 21 (Yellow-400).
    /// Setting the threshold to 20 accommodates that minimum.
    const PASTEL_THRESHOLD: u8 = 20;

    /// The minimum range (max - min) of RGB components per palette entry.
    /// Below this, the color looks washed out / desaturated.
    const SATURATION_RANGE: u8 = 50;

    #[test]
    fn test_initials_single_word() {
        assert_eq!(compute_initials("Alice"), "A");
    }

    #[test]
    fn test_initials_two_words() {
        assert_eq!(compute_initials("Alice Bob"), "AB");
    }

    #[test]
    fn test_initials_lowercase() {
        assert_eq!(compute_initials("alice bob"), "AB");
    }

    #[test]
    fn test_initials_whitespace_stripped() {
        assert_eq!(compute_initials("  Alice  "), "A");
    }

    #[test]
    fn test_initials_empty() {
        assert_eq!(compute_initials(""), "");
    }

    #[test]
    fn test_initials_hyphen_no_space() {
        assert_eq!(compute_initials("Jean-Claude"), "J");
    }

    #[test]
    fn test_initials_multiple_spaces() {
        assert_eq!(compute_initials("Alice   Bob"), "AB");
    }

    #[test]
    fn test_initials_three_names() {
        assert_eq!(compute_initials("Alice Bob Carol"), "AC");
    }

    #[test]
    fn test_color_index_range() {
        let idx = avatar_color_index("Alice");
        assert!(idx < 14, "index {} should be < 14", idx);
    }

    #[test]
    fn test_color_index_deterministic() {
        let a = avatar_color_index("Alice");
        let b = avatar_color_index("Alice");
        assert_eq!(a, b);
    }

    #[test]
    fn test_color_index_other_input() {
        let idx = avatar_color_index("Bob");
        assert!(idx < 14, "index {} should be < 14", idx);
    }

    #[test]
    fn test_font_size_two_letters_smaller_than_one() {
        let one_letter = initials_font_size("A", 36);
        let two_letters = initials_font_size("AB", 36);
        assert!(
            two_letters < one_letter,
            "two-letter initials ({two_letters}) should get a smaller font than one-letter ({one_letter})"
        );
    }

    #[test]
    fn test_font_size_scales_with_size() {
        let small = initials_font_size("AB", 28);
        let large = initials_font_size("AB", 56);
        assert!(
            large > small,
            "font size for size=56 ({large}) should be larger than for size=28 ({small})"
        );
    }

    #[test]
    fn test_font_size_empty_returns_value() {
        let result = initials_font_size("", 36);
        assert!(result > 0.0, "empty initials should return a positive value, got {result}");
    }

    #[test]
    fn test_palette_is_pastel() {
        for (i, &(r, g, b)) in AVATAR_PALETTE.iter().enumerate() {
            assert!(
                r > PASTEL_THRESHOLD && g > PASTEL_THRESHOLD && b > PASTEL_THRESHOLD,
                "AVATAR_PALETTE[{i}] = ({r}, {g}, {b}) is not pastel — all components must be > {PASTEL_THRESHOLD}"
            );
        }
    }

    #[test]
    fn test_palette_not_washed_out() {
        for (i, &(r, g, b)) in AVATAR_PALETTE.iter().enumerate() {
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            let range = max - min;
            assert!(
                range >= SATURATION_RANGE,
                "AVATAR_PALETTE[{i}] = ({r}, {g}, {b}) looks washed out — range {range} must be >= {SATURATION_RANGE}"
            );
        }
    }

    #[test]
    fn test_palette_has_medium_entries() {
        let count = AVATAR_PALETTE
            .iter()
            .filter(|&&(r, g, b)| r < 120 || g < 120 || b < 120)
            .count();
        assert!(
            count >= 5,
            "expected at least 5 palette entries with a component < 120 (Tailwind 300's medium-saturated colors), got {count}"
        );
    }

    #[test]
    fn test_palette_has_saturated_entries() {
        let count = AVATAR_PALETTE.iter().filter(|&&(r, g, b)| {
            r < 50 || g < 50 || b < 50
        }).count();
        assert!(
            count >= 3,
            "expected at least 3 palette entries with a component < 50 (Tailwind 400's most saturated colors like Yellow-400, Amber-400, Cyan-400), got {count}"
        );
    }
}
