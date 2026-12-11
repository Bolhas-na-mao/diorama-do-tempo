use glam::{Mat3, Mat4};

use crate::{cube, vertex::Vertex};

/// Uma forma sendo montada, peça por peça, antes de ir para a GPU.
#[derive(Default)]
pub struct Shape {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

impl Shape {
    /// Acrescenta um cubo de lado 1, levado ao seu lugar e tamanho pela matriz.
    pub fn add_cube(&mut self, transform: Mat4, color: [f32; 3]) {
        // Os índices do cubo começam em 0; os desta peça, depois das anteriores.
        let first = self.vertices.len() as u16;

        // As normais precisam de uma matriz própria, que não as entorte ao esticar a peça.
        let normal_transform = Mat3::from_mat4(transform).inverse().transpose();

        for (position, normal) in cube::CORNERS {
            self.vertices.push(Vertex {
                position: transform.transform_point3(position).to_array(),
                color,
                normal: (normal_transform * normal).normalize().to_array(),
            });
        }
        for index in cube::INDICES {
            self.indices.push(first + index);
        }
    }
}
