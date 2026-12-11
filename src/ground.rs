use crate::vertex::Vertex;

/// Verde de grama, em valores lineares.
const GREEN: [f32; 3] = [0.212, 0.445, 0.130];

const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// Um quadrado de 3 por 3, na altura da base do cubo.
#[rustfmt::skip]
pub const VERTICES: [Vertex; 4] = [
    Vertex { position: [-1.5, -0.5,  1.5], color: GREEN, normal: UP },
    Vertex { position: [ 1.5, -0.5,  1.5], color: GREEN, normal: UP },
    Vertex { position: [ 1.5, -0.5, -1.5], color: GREEN, normal: UP },
    Vertex { position: [-1.5, -0.5, -1.5], color: GREEN, normal: UP },
];

pub const INDICES: [u16; 6] = [0, 1, 2, 0, 2, 3];
