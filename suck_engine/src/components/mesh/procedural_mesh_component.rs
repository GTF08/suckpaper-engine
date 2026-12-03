use glam::Vec3;
use serde::{Deserialize, Serialize};
use suck_engine_derive::Inspect;

use crate::{
    assets::{AssetId, AssetRef, MaterialAsset}, math::noise::value_noise::ValueNoise, structs::{Dirty, mesh_data::MeshData, vertex::Vertex},
};

#[derive(Serialize, Deserialize, Inspect)]
pub struct ProceduralMeshComponent {
    #[inspect(range = 16..=512)]
    pub resolution: Dirty<u32>,
    pub noise: Dirty<ValueNoise>,
    #[inspect(range = 0.0..=1000.0)]
    pub height_scale: Dirty<f32>,
    #[inspect(inline)]
    pub material: AssetRef<MaterialAsset>,
    #[serde(skip)]
    #[inspect(skip)]
    pub mesh: MeshData,
}

impl Default for ProceduralMeshComponent {
    fn default() -> Self {
        Self {
            resolution: Dirty::new(128),
            noise: Dirty::new(ValueNoise::default()),
            height_scale: Dirty::new(15.0_f32),
            material: AssetRef::default(),
            mesh: MeshData {
                vertices: Vec::new(),
                indices: Vec::new(),
            },
        }
    }
}

impl ProceduralMeshComponent {
    pub fn sync_mesh(&mut self) -> bool {
        let mut changed = false;
        self.resolution.sync(|_| changed = true);
        self.noise.sync(|_| changed = true);
        self.height_scale.sync(|_| changed = true);
        if changed {
            self.rebuild();
        }
        changed
    }

    fn rebuild(&mut self) {
        let n = (*self.resolution.get()).max(2);
        let noise = self.noise.get();
        let height_scale = *self.height_scale.get();
        let verts_per_side = n + 1;
        let half = n as f32 * 0.5;

        let mut vertices = Vec::with_capacity((verts_per_side * verts_per_side) as usize);
        let mut indices = Vec::with_capacity((n * n * 6) as usize);

        for z in 0..=n {
            let pz = z as f32 - half;
            for x in 0..=n {
                let px = x as f32 - half;
                let y = noise.sample(px, pz) * height_scale;
                vertices.push(Vertex {
                    position: [px, y, pz],
                    normal: [0.0, 1.0, 0.0],
                });
            }
        }

        let eps = 0.5_f32;
        for z in 0..=n {
            for x in 0..=n {
                let idx = (z * verts_per_side + x) as usize;
                let p = vertices[idx].position;
                let h_l = noise.sample(p[0] - eps, p[2]) * height_scale;
                let h_r = noise.sample(p[0] + eps, p[2]) * height_scale;
                let h_d = noise.sample(p[0], p[2] - eps) * height_scale;
                let h_u = noise.sample(p[0], p[2] + eps) * height_scale;

                let normal = Vec3::new(h_l - h_r, 2.0 * eps, h_d - h_u).normalize();
                vertices[idx].normal = normal.to_array();
            }
        }

        for z in 0..n {
            for x in 0..n {
                let i0 = z * verts_per_side + x;
                let i1 = i0 + 1;
                let i2 = i0 + verts_per_side;
                let i3 = i2 + 1;

                indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
            }
        }

        self.mesh = MeshData { vertices, indices };
    }
}

impl super::super::RenderableMesh for ProceduralMeshComponent {
    fn sync(&mut self) -> bool {
        self.sync_mesh()
    }

    fn mesh_data(&self) -> &MeshData {
        &self.mesh
    }

    fn material(&self) -> Option<AssetId<MaterialAsset>> {
        self.material.id
    }
}