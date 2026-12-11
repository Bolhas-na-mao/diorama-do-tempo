use glam::{Mat3, Mat4, Vec3};

use crate::{
    cube,
    round::{self, Solid},
    vertex::Vertex,
};

/// Uma forma sendo montada, peça por peça, antes de ir para a GPU.
#[derive(Default)]
pub struct Shape {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

impl Shape {
    /// Acrescenta um cubo de lado 1, levado ao seu lugar e tamanho pela matriz.
    pub fn add_cube(&mut self, transform: Mat4, color: [f32; 3]) {
        self.add(&cube::CORNERS, &cube::INDICES, transform, color);
    }

    /// Acrescenta um cilindro de pé, com diâmetro e altura 1.
    pub fn add_cylinder(&mut self, transform: Mat4, color: [f32; 3]) {
        let Solid { corners, indices } = round::cylinder();
        self.add(&corners, &indices, transform, color);
    }

    /// Acrescenta uma esfera de diâmetro 1.
    pub fn add_sphere(&mut self, transform: Mat4, color: [f32; 3]) {
        let Solid { corners, indices } = round::sphere();
        self.add(&corners, &indices, transform, color);
    }

    fn add(&mut self, corners: &[(Vec3, Vec3)], indices: &[u16], transform: Mat4, color: [f32; 3]) {
        // Os índices da peça começam em 0; aqui, vêm depois dos anteriores.
        let first = self.vertices.len() as u16;

        // As normais precisam de uma matriz própria, que não as entorte ao esticar a peça.
        let normal_transform = Mat3::from_mat4(transform).inverse().transpose();

        for &(position, normal) in corners {
            self.vertices.push(Vertex {
                position: transform.transform_point3(position).to_array(),
                color,
                normal: (normal_transform * normal).normalize().to_array(),
            });
        }
        for index in indices {
            self.indices.push(first + index);
        }
    }
}

/// Matriz que dá a uma forma de lado 1 este tamanho e este centro.
pub fn place(size: Vec3, center: Vec3) -> Mat4 {
    Mat4::from_translation(center) * Mat4::from_scale(size)
}
