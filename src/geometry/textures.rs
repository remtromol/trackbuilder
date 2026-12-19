use rayon::prelude::*;

pub const TEXTURE_SIZE: u32 = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    Asphalt,
    CheckeredStartFinish,
    Kerbs,
    Gravel,
    Grass,
    Armco,
    Concrete,
    TireWall,
    WoodBark,
}

#[derive(Debug, Clone)]
pub struct ProceduralTexture {
    pub kind: MaterialKind,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub roughness_factor: f32,
    pub metallic_factor: f32,
}

impl ProceduralTexture {
    pub fn encode_png(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut buf, self.width, self.height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            if let Ok(mut writer) = encoder.write_header() {
                let _ = writer.write_image_data(&self.rgba);
            }
        }
        buf
    }
}

/// Synthesize all 9 procedural 1024x1024 Albedo textures in parallel via `rayon`,
/// paired with scalar roughness/metallic factors for lean Godot `.glb` exports.
pub fn generate_all_textures_parallel() -> Vec<ProceduralTexture> {
    let kinds = [
        (MaterialKind::Asphalt, [45, 43, 40, 255], 0.85, 0.0),
        (MaterialKind::CheckeredStartFinish, [235, 232, 225, 255], 0.78, 0.0),
        (MaterialKind::Kerbs, [201, 56, 46, 255], 0.72, 0.0),
        (MaterialKind::Gravel, [181, 156, 119, 255], 0.96, 0.0),
        (MaterialKind::Grass, [68, 98, 69, 255], 0.94, 0.0),
        (MaterialKind::Armco, [168, 172, 176, 255], 0.42, 0.75),
        (MaterialKind::Concrete, [142, 138, 132, 255], 0.90, 0.0),
        (MaterialKind::TireWall, [34, 33, 32, 255], 0.88, 0.0),
        (MaterialKind::WoodBark, [92, 74, 58, 255], 0.92, 0.0),
    ];

    kinds
        .par_iter()
        .map(|&(kind, base_rgba, roughness_factor, metallic_factor)| {
            let pixels = (TEXTURE_SIZE * TEXTURE_SIZE) as usize;
            let mut rgba = Vec::with_capacity(pixels * 4);
            for idx in 0..pixels {
                // Lightweight deterministic grain (expand per material in Milestone 2)
                let grain = ((idx.wrapping_mul(1103515245) >> 24) & 0x0F) as i16 - 8;
                rgba.push((base_rgba[0] as i16 + grain).clamp(0, 255) as u8);
                rgba.push((base_rgba[1] as i16 + grain).clamp(0, 255) as u8);
                rgba.push((base_rgba[2] as i16 + grain).clamp(0, 255) as u8);
                rgba.push(base_rgba[3]);
            }
            ProceduralTexture {
                kind,
                width: TEXTURE_SIZE,
                height: TEXTURE_SIZE,
                rgba,
                roughness_factor,
                metallic_factor,
            }
        })
        .collect()
}
