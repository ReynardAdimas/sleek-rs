//! Static text, theme, and layout preview.

use sleek_core::{Canvas, LinearLayout, Padding, Point, Rect, TextAlign, Theme};

use crate::profile::PANEL_SIZE;

const SETTINGS: [(&str, &str); 4] = [
    ("Brightness", "70"),
    ("Contrast", "50"),
    ("Saturation", "50"),
    ("Backlight", "80"),
];

/// Draws a title, a bordered settings panel, left-aligned labels, centered
/// values, and a fill-sized status area.
pub fn draw(canvas: &mut Canvas<'_>) {
    let theme = Theme::DARK;
    canvas.clear(theme.background);

    let mut root =
        LinearLayout::column(Rect::new(Point::ZERO, PANEL_SIZE), theme.padding, theme.gap);
    let title = root.next_fixed(24);
    canvas.draw_text_aligned(
        title,
        "SLEEK-RS / DISPLAY",
        TextAlign::Left,
        theme.accent_text_style(),
    );

    let body = root.next_fill();
    canvas.fill_rect(body, theme.surface);
    canvas.stroke_rect(body, theme.border);

    let mut rows = LinearLayout::column(body, Padding::all(8), 4);
    for (label, value) in SETTINGS {
        let row = rows.next_fixed(24);
        canvas.fill_rect(row, theme.surface_alt);

        let mut columns = LinearLayout::row(row, Padding::symmetric(8, 0), 4);
        let label_area = columns.next_fixed(104);
        canvas.draw_text_aligned(label_area, label, TextAlign::Left, theme.text_style());

        let value_area = columns.next_fill();
        canvas.draw_text_aligned(
            value_area,
            value,
            TextAlign::Center,
            theme.accent_text_style(),
        );
    }

    let status = rows.next_fill();
    canvas.draw_text_aligned(
        status,
        "TEXT + LAYOUT",
        TextAlign::Center,
        theme.muted_text_style(),
    );
}
