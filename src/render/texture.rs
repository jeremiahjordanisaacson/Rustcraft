use std::error::Error;

pub struct TextureAtlas {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub tile_size: u32,
    pub tiles_per_row: u32,
}

impl TextureAtlas {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Self, Box<dyn Error>> {
        // Generate a procedural texture atlas with 16x16 tiles
        let tile_size = 16u32;
        let tiles_per_row = 16u32;
        let atlas_size = tile_size * tiles_per_row;

        let mut pixels = vec![0u8; (atlas_size * atlas_size * 4) as usize];

        // Generate procedural textures for each block type
        Self::generate_grass_top(&mut pixels, atlas_size, tile_size, 0, 0);
        Self::generate_stone(&mut pixels, atlas_size, tile_size, 1, 0);
        Self::generate_dirt(&mut pixels, atlas_size, tile_size, 2, 0);
        Self::generate_grass_side(&mut pixels, atlas_size, tile_size, 3, 0);
        Self::generate_sand(&mut pixels, atlas_size, tile_size, 4, 0);
        Self::generate_water(&mut pixels, atlas_size, tile_size, 5, 0);
        Self::generate_wood_side(&mut pixels, atlas_size, tile_size, 6, 0);
        Self::generate_wood_top(&mut pixels, atlas_size, tile_size, 7, 0);
        Self::generate_leaves(&mut pixels, atlas_size, tile_size, 8, 0);
        Self::generate_bedrock(&mut pixels, atlas_size, tile_size, 9, 0);
        Self::generate_gravel(&mut pixels, atlas_size, tile_size, 10, 0);
        Self::generate_ore(&mut pixels, atlas_size, tile_size, 11, 0, [30, 30, 30, 255]); // Coal
        Self::generate_ore(&mut pixels, atlas_size, tile_size, 12, 0, [180, 140, 100, 255]); // Iron
        Self::generate_ore(&mut pixels, atlas_size, tile_size, 13, 0, [255, 215, 0, 255]); // Gold
        Self::generate_ore(&mut pixels, atlas_size, tile_size, 14, 0, [0, 200, 255, 255]); // Diamond
        Self::generate_snow(&mut pixels, atlas_size, tile_size, 15, 0);
        Self::generate_ice(&mut pixels, atlas_size, tile_size, 0, 1);

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Texture Atlas"),
            size: wgpu::Extent3d {
                width: atlas_size,
                height: atlas_size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &pixels,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(4 * atlas_size),
                rows_per_image: Some(atlas_size),
            },
            wgpu::Extent3d {
                width: atlas_size,
                height: atlas_size,
                depth_or_array_layers: 1,
            },
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Texture Atlas Sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        Ok(Self {
            texture,
            view,
            sampler,
            tile_size,
            tiles_per_row,
        })
    }

    fn set_pixel(pixels: &mut [u8], atlas_size: u32, x: u32, y: u32, color: [u8; 4]) {
        let idx = ((y * atlas_size + x) * 4) as usize;
        if idx + 3 < pixels.len() {
            pixels[idx..idx + 4].copy_from_slice(&color);
        }
    }

    fn generate_grass_top(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 7 + y * 13) % 20) as i32 - 10;
                let g = (120 + noise).clamp(100, 140) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [60, g, 40, 255]);
            }
        }
    }

    fn generate_stone(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 11 + y * 17) % 30) as i32 - 15;
                let v = (128 + noise).clamp(100, 150) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [v, v, v, 255]);
            }
        }
    }

    fn generate_dirt(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 13 + y * 19) % 25) as i32 - 12;
                let r = (139 + noise).clamp(120, 160) as u8;
                let g = (90 + noise / 2).clamp(70, 110) as u8;
                let b = (60 + noise / 3).clamp(40, 80) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [r, g, b, 255]);
            }
        }
    }

    fn generate_grass_side(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 13 + y * 19) % 25) as i32 - 12;
                if y < 4 {
                    // Grass top
                    let g = (120 + noise).clamp(100, 140) as u8;
                    Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [60, g, 40, 255]);
                } else {
                    // Dirt
                    let r = (139 + noise).clamp(120, 160) as u8;
                    let g = (90 + noise / 2).clamp(70, 110) as u8;
                    let b = (60 + noise / 3).clamp(40, 80) as u8;
                    Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [r, g, b, 255]);
                }
            }
        }
    }

    fn generate_sand(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 17 + y * 23) % 20) as i32 - 10;
                let r = (220 + noise).clamp(200, 240) as u8;
                let g = (200 + noise).clamp(180, 220) as u8;
                let b = (140 + noise).clamp(120, 160) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [r, g, b, 255]);
            }
        }
    }

    fn generate_water(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 7 + y * 11) % 15) as i32 - 7;
                let b = (180 + noise).clamp(160, 200) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [40, 80, b, 180]);
            }
        }
    }

    fn generate_wood_side(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 5 + y * 37) % 20) as i32 - 10;
                let stripe = if (y / 4) % 2 == 0 { 10 } else { -10 };
                let r = (139 + noise + stripe).clamp(100, 170) as u8;
                let g = (90 + noise / 2 + stripe / 2).clamp(60, 120) as u8;
                let b = (40 + noise / 3).clamp(20, 60) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [r, g, b, 255]);
            }
        }
    }

    fn generate_wood_top(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        let center = tile_size as f32 / 2.0;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let dx = x as f32 - center;
                let dy = y as f32 - center;
                let dist = (dx * dx + dy * dy).sqrt();
                let ring = (dist * 0.8) as i32 % 3;
                let noise = ((x * 11 + y * 13) % 15) as i32 - 7;
                let base = 139 - ring * 15;
                let r = (base + noise).clamp(80, 170) as u8;
                let g = (base / 2 + noise / 2).clamp(40, 100) as u8;
                let b = (base / 4 + noise / 3).clamp(20, 60) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [r, g, b, 255]);
            }
        }
    }

    fn generate_leaves(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 17 + y * 23) % 30) as i32 - 15;
                let g = (100 + noise).clamp(70, 130) as u8;
                let alpha = if (x + y) % 3 == 0 { 220u8 } else { 255u8 };
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [30, g, 20, alpha]);
            }
        }
    }

    fn generate_bedrock(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 23 + y * 29) % 40) as i32 - 20;
                let v = (50 + noise).clamp(20, 80) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [v, v, v, 255]);
            }
        }
    }

    fn generate_gravel(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 31 + y * 37) % 50) as i32 - 25;
                let v = (120 + noise).clamp(80, 160) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [v, v, v, 255]);
            }
        }
    }

    fn generate_ore(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32, ore_color: [u8; 4]) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        // First generate stone background
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 11 + y * 17) % 30) as i32 - 15;
                let v = (128 + noise).clamp(100, 150) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [v, v, v, 255]);
            }
        }
        // Add ore spots
        let spots = [(4, 4), (8, 6), (12, 4), (6, 10), (10, 12), (4, 12)];
        for (sx, sy) in spots {
            for dy in 0..3 {
                for dx in 0..3 {
                    let px = base_x + sx + dx;
                    let py = base_y + sy + dy;
                    if px < base_x + tile_size && py < base_y + tile_size {
                        Self::set_pixel(pixels, atlas_size, px, py, ore_color);
                    }
                }
            }
        }
    }

    fn generate_snow(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 7 + y * 11) % 15) as i32 - 7;
                let v = (245 + noise).clamp(230, 255) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [v, v, v, 255]);
            }
        }
    }

    fn generate_ice(pixels: &mut [u8], atlas_size: u32, tile_size: u32, tx: u32, ty: u32) {
        let base_x = tx * tile_size;
        let base_y = ty * tile_size;
        for y in 0..tile_size {
            for x in 0..tile_size {
                let noise = ((x * 13 + y * 17) % 20) as i32 - 10;
                let r = (180 + noise).clamp(160, 200) as u8;
                let g = (200 + noise).clamp(180, 220) as u8;
                let b = (240 + noise).clamp(220, 255) as u8;
                Self::set_pixel(pixels, atlas_size, base_x + x, base_y + y, [r, g, b, 200]);
            }
        }
    }
}
