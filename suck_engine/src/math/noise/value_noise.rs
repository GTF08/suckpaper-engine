use glam::Vec2;
use serde::{Serialize, Deserialize};
use suck_engine_derive::Inspect;

#[derive(Serialize, Deserialize, Inspect)]
pub struct ValueNoise {
    
    pub seed: u32,
    #[inspect(range = 0.005..=0.5)]
    pub frequency: f32,
    #[inspect(range = 1..=16)]
    pub octaves: u32,
    #[inspect(range = 1.5..=3.5)]
    pub lacunarity: f32,
    #[inspect(range = 0.1..=0.9)]
    pub persistence: f32,
}

impl Default for ValueNoise {
    fn default() -> Self {
        Self {
            seed: 42,
            frequency: 0.005_f32,
            octaves: 4,
            lacunarity: 2.05,
            persistence: 0.48,
        }
    }
}

impl ValueNoise {
    /// Возвращает нормализованный fBm-шум строго в диапазоне [0.0 .. 1.0]
    pub fn sample(&self, x: f32, z: f32) -> f32 {
        let mut amp = 1.0;
        let mut max_amp = 0.0;
        let mut freq = self.frequency;
        let mut sum = 0.0;

        for i in 0..self.octaves.max(1) {
            let octave_seed = self.seed.wrapping_add(i.wrapping_mul(1013));
            let n = Self::value_noise(x * freq, z * freq, octave_seed);

            sum += n * amp;
            max_amp += amp;
            freq *= self.lacunarity;
            amp *= self.persistence;
        }

        (sum / max_amp).clamp(0.0, 1.0)
    }

    fn value_noise(x: f32, z: f32, seed: u32) -> f32 {
        let xi = x.floor() as i32;
        let zi = z.floor() as i32;
        let xf = x - xi as f32;
        let zf = z - zi as f32;

        // Плавная кривая Кен Перлина (6t^5 - 15t^4 + 10t^3)
        let u = xf * xf * xf * (xf * (xf * 6.0 - 15.0) + 10.0);
        let v = zf * zf * zf * (zf * (zf * 6.0 - 15.0) + 10.0);

        let aa = Self::hash2d(xi, zi, seed);
        let ba = Self::hash2d(xi + 1, zi, seed);
        let ab = Self::hash2d(xi, zi + 1, seed);
        let bb = Self::hash2d(xi + 1, zi + 1, seed);

        let x1 = aa + u * (ba - aa);
        let x2 = ab + u * (bb - ab);
        x1 + v * (x2 - x1)
    }

    fn hash2d(x: i32, z: i32, seed: u32) -> f32 {
        let mut h = (x as u32).wrapping_mul(374761393)
            .wrapping_add((z as u32).wrapping_mul(668265263))
            .wrapping_add(seed.wrapping_mul(1442695041));
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        ((h ^ (h >> 16)) & 0x00FF_FFFF) as f32 / 16777215.0
    }

    /// Удобный хелпер для генерации в точке Vec2
    pub fn sample_vec2(&self, p: Vec2) -> f32 {
        self.sample(p.x, p.y)
    }
}