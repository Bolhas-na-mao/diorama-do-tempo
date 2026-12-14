use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

/// Os valores que valem para a cena inteira, na mesma ordem do shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SceneUniform {
    view_projection: [[f32; 4]; 4],
    sun_view_projection: [[f32; 4]; 4],
    /// O caminho contrário da view_projection: da tela para o mundo.
    inverse_view_projection: [[f32; 4]; 4],
    /// Os uniforms são lidos de 4 em 4 números: nestes três, o último é só preenchimento.
    to_sun: [f32; 4],
    sunlight: [f32; 4],
    ambient: [f32; 4],
}

impl SceneUniform {
    pub fn new(
        view_projection: Mat4,
        sun_view_projection: Mat4,
        to_sun: Vec3,
        sunlight: Vec3,
        ambient: Vec3,
    ) -> Self {
        Self {
            view_projection: view_projection.to_cols_array_2d(),
            sun_view_projection: sun_view_projection.to_cols_array_2d(),
            inverse_view_projection: view_projection.inverse().to_cols_array_2d(),
            to_sun: to_sun.extend(0.0).to_array(),
            sunlight: sunlight.extend(0.0).to_array(),
            ambient: ambient.extend(0.0).to_array(),
        }
    }
}
