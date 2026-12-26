pub type Color = (u8, u8, u8);

pub const GOLD: Color = (255, 187, 51);
pub const AMBER: Color = (255, 122, 26);
pub const TEAL: Color = (46, 224, 196);
pub const BLUE: Color = (96, 165, 250);
pub const RED: Color = (255, 82, 92);
pub const GREEN: Color = (120, 230, 140);
pub const MAGENTA: Color = (255, 105, 180);
pub const CREAM: Color = (242, 233, 216);
pub const DIM: Color = (148, 138, 122);
pub const FAINT: Color = (98, 92, 84);

pub fn lerp(a: Color, b: Color, t: f32) -> Color {
    let m = |x: u8, y: u8| {
        (x as f32 + (y as f32 - x as f32) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}
