// SPDX-License-Identifier: GPL-3.0-only
//! Text shaping and rasterization with cosmic-text.

use cosmic_text::{
    Attrs, Buffer, Color as CosmicColor, Family, FontSystem, Metrics, Shaping, SwashCache, Weight,
};

use super::canvas::{Canvas, Rgba};

pub struct TextRenderer {
    font_system: FontSystem,
    swash: SwashCache,
    families: Vec<String>,
    bold: bool,
}

impl TextRenderer {
    pub fn new(families: Vec<String>, bold: bool) -> Self {
        Self {
            font_system: FontSystem::new(),
            swash: SwashCache::new(),
            families,
            bold,
        }
    }

    fn attrs(&self) -> Attrs<'_> {
        let family = self
            .families
            .first()
            .map(|name| Family::Name(name.as_str()))
            .unwrap_or(Family::SansSerif);
        Attrs::new().family(family).weight(if self.bold {
            Weight::BOLD
        } else {
            Weight::NORMAL
        })
    }

    pub fn measure(&mut self, text: &str, size: f32) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(size, size * 1.25));
        buffer.set_text(text, &self.attrs(), Shaping::Advanced, None);
        buffer.set_size(None, None);
        buffer.shape_until_scroll(&mut self.font_system, false);
        buffer
            .layout_runs()
            .next()
            .map(|run| run.line_w)
            .unwrap_or(0.0)
    }

    /// Fit text to max_width, truncating with an ellipsis when needed.
    pub fn fit(&mut self, text: &str, size: f32, max_width: f32) -> String {
        if max_width <= 0.0 {
            return String::new();
        }
        if self.measure(text, size) <= max_width {
            return text.to_string();
        }
        let mut chars: Vec<char> = text.chars().take(256).collect();
        while !chars.is_empty() {
            chars.pop();
            let candidate = format!("{}…", chars.iter().collect::<String>());
            if self.measure(&candidate, size) <= max_width {
                return candidate;
            }
        }
        "…".to_string()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        canvas: &mut Canvas,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        color: Rgba,
        max_width: f32,
    ) -> f32 {
        if text.is_empty() || max_width <= 0.0 {
            return 0.0;
        }
        let fitted = self.fit(text, size, max_width);
        let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(size, size * 1.25));
        buffer.set_text(&fitted, &self.attrs(), Shaping::Advanced, None);
        buffer.set_size(Some(max_width), Some(size * 1.6));
        let cosmic = CosmicColor::rgba(color.0, color.1, color.2, color.3);
        let origin_x = x.round() as i32;
        let origin_y = y.round() as i32;
        buffer.draw(
            &mut self.font_system,
            &mut self.swash,
            cosmic,
            |gx, gy, _w, _h, pixel| {
                let (r, g, b, a) = pixel.as_rgba_tuple();
                if a == 0 {
                    return;
                }
                canvas.blend_pixel(origin_x + gx, origin_y + gy, r, g, b, a);
            },
        );
        self.buffer_width(&mut buffer).min(max_width)
    }

    fn buffer_width(&mut self, buffer: &mut Buffer) -> f32 {
        buffer
            .layout_runs()
            .next()
            .map(|run| run.line_w)
            .unwrap_or(0.0)
    }
}
