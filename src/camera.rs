use glam::{
    Mat4, Vec3,
    camera::rh::{proj::directx::perspective, view::look_at_mat4},
};

/// Matriz que leva um ponto do mundo para a tela, vista por uma câmera parada.
pub fn view_projection(width: u32, height: u32) -> Mat4 {
    // De onde a câmera olha, para onde olha e qual lado é "para cima".
    let view = look_at_mat4(Vec3::new(2.9, 2.4, 4.0), Vec3::ZERO, Vec3::Y);

    // A perspectiva. O wgpu usa a convenção de profundidade do DirectX: de 0 a 1.
    let aspect = width as f32 / height as f32;
    let projection = perspective(45_f32.to_radians(), aspect, 0.1, 100.0);

    // Lê-se da direita para a esquerda: primeiro a câmera, depois a perspectiva.
    projection * view
}
