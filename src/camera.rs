use glam::{
    Mat4, Vec3,
    camera::rh::{proj::directx::perspective, view::look_at_mat4},
};

/// O ponto para onde a câmera olha, acima do chão para o céu caber na tela.
const TARGET: Vec3 = Vec3::new(0.0, 1.5, 0.0);

/// Uma câmera que gira em torno do centro da cena. Ângulos em graus.
pub struct Camera {
    /// De que lado ela está: 0 é o sul, 90 é o leste.
    yaw: f32,
    /// A altura: 0 é rente ao chão, 90 é bem de cima.
    pitch: f32,
    distance: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 143.0,
            pitch: 26.0,
            distance: 26.0,
        }
    }
}

impl Camera {
    /// Gira a câmera. Os limites impedem que ela entre no chão ou vire de ponta-cabeça.
    pub fn orbit(&mut self, yaw: f32, pitch: f32) {
        self.yaw += yaw;
        self.pitch = (self.pitch + pitch).clamp(5.0, 85.0);
    }

    /// Aproxima (menor que 1) ou afasta (maior que 1) a câmera, dentro de limites.
    pub fn zoom(&mut self, factor: f32) {
        self.distance = (self.distance * factor).clamp(10.0, 45.0);
    }

    /// Onde a câmera está, no mundo.
    pub fn eye(&self, width: u32, height: u32) -> Vec3 {
        // Numa janela estreita, a câmera se afasta para a cena caber na largura.
        let aspect = width as f32 / height as f32;
        TARGET + self.direction() * self.distance / aspect.min(1.0)
    }

    /// Matriz que leva um ponto do mundo para a tela.
    pub fn view_projection(&self, width: u32, height: u32) -> Mat4 {
        let aspect = width as f32 / height as f32;
        let view = look_at_mat4(self.eye(width, height), TARGET, Vec3::Y);

        // A perspectiva. O wgpu usa a convenção de profundidade do DirectX: de 0 a 1.
        let projection = perspective(45_f32.to_radians(), aspect, 0.1, 100.0);

        // Lê-se da direita para a esquerda: primeiro a câmera, depois a perspectiva.
        projection * view
    }

    /// Para a direita e para cima, do ponto de vista da câmera, com comprimento 1.
    pub fn axes(&self) -> (Vec3, Vec3) {
        let forward = -self.direction();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        (right, up)
    }

    /// Direção do centro da cena até a câmera, com comprimento 1.
    fn direction(&self) -> Vec3 {
        let yaw = self.yaw.to_radians();
        let pitch = self.pitch.to_radians();

        Vec3::new(
            pitch.cos() * yaw.sin(),
            pitch.sin(),
            pitch.cos() * yaw.cos(),
        )
    }
}
