//! A UI drawn in the picture's own pixels: rectangles, bars, text in a built-in 5 x 7 font, and menus that keys, a
//! mouse or a gamepad can work. Nothing is kept between frames: a game fills a `Ui` every frame (`Play::ui`) and
//! the renderer draws its quads over the finished picture.

use bytemuck::{Pod, Zeroable};

/// One rectangle or one letter.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct UiQuad {
    /// x, y, width, height in picture px, from the top left.
    pub rect: [f32; 4],
    /// The letter's place in the font picture; width 0 for a plain rectangle.
    pub uv: [f32; 4],
    pub colour: [u8; 4],
}

/// Red, green, blue, opacity.
pub type Colour = [u8; 4];
pub const WHITE: Colour = [240, 236, 222, 255];
pub const DIM: Colour = [150, 148, 140, 255];
pub const INK: Colour = [14, 14, 20, 255];
pub const GOLD: Colour = [236, 190, 96, 255];
pub const RED: Colour = [196, 62, 54, 255];

/// A letter is 5 px wide and 7 tall; letters stand 6 px apart and lines 9.
pub const ADVANCE: f32 = 6.0;
pub const LINE: f32 = 9.0;
/// The font picture: every letter from space to `~` in a row, each in a cell of 6 x 8 px.
pub const FONT_SIZE: (u32, u32) = (95 * 6, 8);

/// The letters from space to `~`, five columns each, the top row in the lowest bit.
const FONT: [[u8; 5]; 95] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], [0x00, 0x00, 0x5F, 0x00, 0x00], [0x00, 0x07, 0x00, 0x07, 0x00], [0x14, 0x7F, 0x14, 0x7F, 0x14],
    [0x24, 0x2A, 0x7F, 0x2A, 0x12], [0x23, 0x13, 0x08, 0x64, 0x62], [0x36, 0x49, 0x55, 0x22, 0x50], [0x00, 0x05, 0x03, 0x00, 0x00],
    [0x00, 0x1C, 0x22, 0x41, 0x00], [0x00, 0x41, 0x22, 0x1C, 0x00], [0x14, 0x08, 0x3E, 0x08, 0x14], [0x08, 0x08, 0x3E, 0x08, 0x08],
    [0x00, 0x50, 0x30, 0x00, 0x00], [0x08, 0x08, 0x08, 0x08, 0x08], [0x00, 0x60, 0x60, 0x00, 0x00], [0x20, 0x10, 0x08, 0x04, 0x02],
    [0x3E, 0x51, 0x49, 0x45, 0x3E], [0x00, 0x42, 0x7F, 0x40, 0x00], [0x42, 0x61, 0x51, 0x49, 0x46], [0x21, 0x41, 0x45, 0x4B, 0x31],
    [0x18, 0x14, 0x12, 0x7F, 0x10], [0x27, 0x45, 0x45, 0x45, 0x39], [0x3C, 0x4A, 0x49, 0x49, 0x30], [0x01, 0x71, 0x09, 0x05, 0x03],
    [0x36, 0x49, 0x49, 0x49, 0x36], [0x06, 0x49, 0x49, 0x29, 0x1E], [0x00, 0x36, 0x36, 0x00, 0x00], [0x00, 0x56, 0x36, 0x00, 0x00],
    [0x08, 0x14, 0x22, 0x41, 0x00], [0x14, 0x14, 0x14, 0x14, 0x14], [0x00, 0x41, 0x22, 0x14, 0x08], [0x02, 0x01, 0x51, 0x09, 0x06],
    [0x32, 0x49, 0x79, 0x41, 0x3E], [0x7E, 0x11, 0x11, 0x11, 0x7E], [0x7F, 0x49, 0x49, 0x49, 0x36], [0x3E, 0x41, 0x41, 0x41, 0x22],
    [0x7F, 0x41, 0x41, 0x22, 0x1C], [0x7F, 0x49, 0x49, 0x49, 0x41], [0x7F, 0x09, 0x09, 0x09, 0x01], [0x3E, 0x41, 0x49, 0x49, 0x7A],
    [0x7F, 0x08, 0x08, 0x08, 0x7F], [0x00, 0x41, 0x7F, 0x41, 0x00], [0x20, 0x40, 0x41, 0x3F, 0x01], [0x7F, 0x08, 0x14, 0x22, 0x41],
    [0x7F, 0x40, 0x40, 0x40, 0x40], [0x7F, 0x02, 0x0C, 0x02, 0x7F], [0x7F, 0x04, 0x08, 0x10, 0x7F], [0x3E, 0x41, 0x41, 0x41, 0x3E],
    [0x7F, 0x09, 0x09, 0x09, 0x06], [0x3E, 0x41, 0x51, 0x21, 0x5E], [0x7F, 0x09, 0x19, 0x29, 0x46], [0x46, 0x49, 0x49, 0x49, 0x31],
    [0x01, 0x01, 0x7F, 0x01, 0x01], [0x3F, 0x40, 0x40, 0x40, 0x3F], [0x1F, 0x20, 0x40, 0x20, 0x1F], [0x3F, 0x40, 0x38, 0x40, 0x3F],
    [0x63, 0x14, 0x08, 0x14, 0x63], [0x07, 0x08, 0x70, 0x08, 0x07], [0x61, 0x51, 0x49, 0x45, 0x43], [0x00, 0x7F, 0x41, 0x41, 0x00],
    [0x02, 0x04, 0x08, 0x10, 0x20], [0x00, 0x41, 0x41, 0x7F, 0x00], [0x04, 0x02, 0x01, 0x02, 0x04], [0x40, 0x40, 0x40, 0x40, 0x40],
    [0x00, 0x01, 0x02, 0x04, 0x00], [0x20, 0x54, 0x54, 0x54, 0x78], [0x7F, 0x48, 0x44, 0x44, 0x38], [0x38, 0x44, 0x44, 0x44, 0x20],
    [0x38, 0x44, 0x44, 0x48, 0x7F], [0x38, 0x54, 0x54, 0x54, 0x18], [0x08, 0x7E, 0x09, 0x01, 0x02], [0x0C, 0x52, 0x52, 0x52, 0x3E],
    [0x7F, 0x08, 0x04, 0x04, 0x78], [0x00, 0x44, 0x7D, 0x40, 0x00], [0x20, 0x40, 0x44, 0x3D, 0x00], [0x7F, 0x10, 0x28, 0x44, 0x00],
    [0x00, 0x41, 0x7F, 0x40, 0x00], [0x7C, 0x04, 0x18, 0x04, 0x78], [0x7C, 0x08, 0x04, 0x04, 0x78], [0x38, 0x44, 0x44, 0x44, 0x38],
    [0x7C, 0x14, 0x14, 0x14, 0x08], [0x08, 0x14, 0x14, 0x18, 0x7C], [0x7C, 0x08, 0x04, 0x04, 0x08], [0x48, 0x54, 0x54, 0x54, 0x20],
    [0x04, 0x3F, 0x44, 0x40, 0x20], [0x3C, 0x40, 0x40, 0x20, 0x7C], [0x1C, 0x20, 0x40, 0x20, 0x1C], [0x3C, 0x40, 0x30, 0x40, 0x3C],
    [0x44, 0x28, 0x10, 0x28, 0x44], [0x0C, 0x50, 0x50, 0x50, 0x3C], [0x44, 0x64, 0x54, 0x4C, 0x44], [0x00, 0x08, 0x36, 0x41, 0x00],
    [0x00, 0x00, 0x7F, 0x00, 0x00], [0x00, 0x41, 0x36, 0x08, 0x00], [0x08, 0x04, 0x08, 0x10, 0x08],
];

/// The font as a picture of one byte a pixel (255 where a letter has ink), `FONT_SIZE` px.
pub fn font_picture() -> Vec<u8> {
    let (w, h) = (FONT_SIZE.0 as usize, FONT_SIZE.1 as usize);
    let mut px = vec![0u8; w * h];
    for (n, glyph) in FONT.iter().enumerate() {
        for (x, column) in glyph.iter().enumerate() {
            for y in 0..7 {
                if column >> y & 1 == 1 {
                    px[y * w + n * 6 + x] = 255;
                }
            }
        }
    }
    px
}

/// What was pressed since the last frame, by keys, mouse or gamepad.
#[derive(Clone, Copy, Default)]
pub struct UiInput {
    pub up: bool,
    pub down: bool,
    pub accept: bool,
    /// Escape, or a gamepad's Start.
    pub back: bool,
    /// Where the mouse is, in picture px; `None` when it is not over the picture or has not moved.
    pub pointer: Option<[f32; 2]>,
    /// The mouse was moved this frame, so it and not the keys says what is chosen.
    pub moved: bool,
    pub click: bool,
}

/// A frame's UI. `size` is the picture's, in px.
#[derive(Default)]
pub struct Ui {
    pub quads: Vec<UiQuad>,
    pub size: [f32; 2],
}

/// The width of a line of text, in px.
pub fn width(text: &str, scale: f32) -> f32 {
    (text.chars().count() as f32 * ADVANCE - 1.0).max(0.0) * scale
}

impl Ui {
    /// Empties it for a new frame of a picture this big.
    pub fn clear(&mut self, size: [f32; 2]) {
        self.quads.clear();
        self.size = size;
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Colour) {
        if w > 0.0 && h > 0.0 {
            self.quads.push(UiQuad { rect: [x.round(), y.round(), w.round(), h.round()], uv: [0.0; 4], colour });
        }
    }

    /// The outline of a rectangle, 1 px thick, inside it.
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Colour) {
        self.rect(x, y, w, 1.0, colour);
        self.rect(x, y + h - 1.0, w, 1.0, colour);
        self.rect(x, y + 1.0, 1.0, h - 2.0, colour);
        self.rect(x + w - 1.0, y + 1.0, 1.0, h - 2.0, colour);
    }

    /// Darkens the whole picture: 0 not at all, 1 to black.
    pub fn dim(&mut self, by: f32) {
        self.rect(0.0, 0.0, self.size[0], self.size[1], [8, 8, 14, (by.clamp(0.0, 1.0) * 255.0) as u8]);
    }

    /// A dark box with a thin edge, to put text on.
    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x, y, w, h, [12, 12, 18, 215]);
        self.frame(x, y, w, h, [96, 92, 84, 255]);
    }

    /// A bar that is `part` (0..1) full.
    pub fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, part: f32, fill: Colour, back: Colour) {
        self.rect(x, y, w, h, INK);
        self.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, back);
        self.rect(x + 1.0, y + 1.0, ((w - 2.0) * part.clamp(0.0, 1.0)).ceil(), h - 2.0, fill);
    }

    /// Text with its top left at x, y; `scale` whole picture px to a font px. A character the font does not have
    /// is drawn as `?`. Returns the width.
    pub fn text(&mut self, x: f32, y: f32, scale: f32, colour: Colour, text: &str) -> f32 {
        let (x, y) = (x.round(), y.round());
        for (n, c) in text.chars().enumerate() {
            let code = if (' '..='~').contains(&c) { c as u32 - 32 } else { '?' as u32 - 32 };
            if code != 0 {
                self.quads.push(UiQuad { rect: [x + n as f32 * ADVANCE * scale, y, 5.0 * scale, 7.0 * scale], uv: [code as f32 * 6.0, 0.0, 5.0, 7.0], colour });
            }
        }
        width(text, scale)
    }

    /// Text with a dark copy one font px down and right of it, so it reads on any ground.
    pub fn label(&mut self, x: f32, y: f32, scale: f32, colour: Colour, text: &str) -> f32 {
        self.text(x + scale, y + scale, scale, [INK[0], INK[1], INK[2], colour[3]], text);
        self.text(x, y, scale, colour, text)
    }

    /// A label in the middle of the picture's width.
    pub fn centred(&mut self, y: f32, scale: f32, colour: Colour, text: &str) {
        self.label(((self.size[0] - width(text, scale)) * 0.5).floor(), y, scale, colour, text);
    }
}

/// A list of things to choose from, in the middle of the picture under a heading. Up and down (or the mouse) move
/// the choice, accept (or a click on an item) takes it.
pub struct Menu {
    pub heading: String,
    pub items: Vec<String>,
    pub chosen: usize,
}

impl Menu {
    pub fn new(heading: &str, items: &[&str]) -> Menu {
        Menu { heading: heading.to_string(), items: items.iter().map(|s| s.to_string()).collect(), chosen: 0 }
    }

    /// Where each item is: x, y, width, height.
    fn rows(&self, size: [f32; 2]) -> Vec<[f32; 4]> {
        let w = self.items.iter().map(|i| width(i, 1.0)).fold(60.0, f32::max) + 24.0;
        let top = (size[1] * 0.5 - 4.0).floor();
        (0..self.items.len()).map(|n| [((size[0] - w) * 0.5).floor(), top + n as f32 * 14.0, w, 13.0]).collect()
    }

    /// Takes a frame's input. Returns the item taken, if one was.
    pub fn step(&mut self, input: &UiInput, size: [f32; 2]) -> Option<usize> {
        let n = self.items.len();
        if n == 0 {
            return None;
        }
        if input.up {
            self.chosen = (self.chosen + n - 1) % n;
        }
        if input.down {
            self.chosen = (self.chosen + 1) % n;
        }
        let under = input.pointer.and_then(|p| self.rows(size).iter().position(|r| p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]));
        if let (Some(i), true) = (under, input.moved || input.click) {
            self.chosen = i;
        }
        if input.accept || (input.click && under.is_some()) {
            return Some(self.chosen.min(n - 1));
        }
        None
    }

    pub fn draw(&self, ui: &mut Ui) {
        let rows = self.rows(ui.size);
        let Some(first) = rows.first() else { return };
        ui.centred(first[1] - 34.0, 2.0, WHITE, &self.heading);
        for (n, (r, item)) in rows.iter().zip(&self.items).enumerate() {
            let on = n == self.chosen;
            if on {
                ui.panel(r[0], r[1], r[2], r[3]);
                ui.text(r[0] + 5.0, r[1] + 3.0, 1.0, GOLD, ">");
            }
            ui.label(((ui.size[0] - width(item, 1.0)) * 0.5).floor(), r[1] + 3.0, 1.0, if on { GOLD } else { WHITE }, item);
        }
    }
}
