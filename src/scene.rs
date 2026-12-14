use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};

/// Os valores que valem para a cena inteira, do jeito confortável de montar no Rust.
pub struct Scene {
    /// Leva um ponto do mundo para a tela.
    pub view_projection: Mat4,
    /// Leva um ponto do mundo para o mapa de sombra.
    pub sun_view_projection: Mat4,
    /// Onde a câmera está, e para a direita e para cima do ponto de vista dela.
    pub camera_position: Vec3,
    pub camera_right: Vec3,
    pub camera_up: Vec3,
    /// Direção da cena para o Sol, com comprimento 1.
    pub to_sun: Vec3,
    /// Onde o disco do Sol é desenhado, sobre o caminho.
    pub sun_position: Vec3,
    /// A cor da luz direta do Sol.
    pub sunlight: Vec3,
    /// A luz que vem do céu inteiro.
    pub ambient: Vec3,
    /// A cor média do horizonte, para o céu abaixo dele.
    pub horizon: Vec3,
    /// Quanto o céu girou e a latitude, em radianos: o que as estrelas precisam para achar seu lugar.
    pub sidereal_angle: f32,
    pub latitude: f32,
    /// O tamanho da tela em pixels do CSS, que não mudam com a densidade da tela.
    pub screen: Vec2,
}

/// Os mesmos valores, no formato que a GPU lê, na mesma ordem do shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SceneUniform {
    view_projection: [[f32; 4]; 4],
    sun_view_projection: [[f32; 4]; 4],
    /// O caminho contrário da view_projection: da tela para o mundo.
    inverse_view_projection: [[f32; 4]; 4],
    /// Os uniforms são lidos de 4 em 4 números: nos vetores, o último é só preenchimento.
    camera_position: [f32; 4],
    camera_right: [f32; 4],
    camera_up: [f32; 4],
    to_sun: [f32; 4],
    sun_position: [f32; 4],
    sunlight: [f32; 4],
    ambient: [f32; 4],
    horizon: [f32; 4],
    /// O giro do céu, a latitude e o tamanho da tela.
    sky: [f32; 4],
}

impl Scene {
    pub fn to_uniform(&self) -> SceneUniform {
        let vector = |value: Vec3| value.extend(0.0).to_array();
        SceneUniform {
            view_projection: self.view_projection.to_cols_array_2d(),
            sun_view_projection: self.sun_view_projection.to_cols_array_2d(),
            inverse_view_projection: self.view_projection.inverse().to_cols_array_2d(),
            camera_position: vector(self.camera_position),
            camera_right: vector(self.camera_right),
            camera_up: vector(self.camera_up),
            to_sun: vector(self.to_sun),
            sun_position: vector(self.sun_position),
            sunlight: vector(self.sunlight),
            ambient: vector(self.ambient),
            horizon: vector(self.horizon),
            sky: [
                self.sidereal_angle,
                self.latitude,
                self.screen.x,
                self.screen.y,
            ],
        }
    }
}
