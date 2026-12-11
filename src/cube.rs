use crate::vertex::Vertex;

// Cores em valores lineares.
const PINK: [f32; 3] = [0.879, 0.386, 0.991];
const YELLOW: [f32; 3] = [1.0, 0.630, 0.188];
const PURPLE: [f32; 3] = [0.033, 0.025, 0.034];

/// Os 8 cantos do cubo. Eixos: x = leste, y = cima, z = sul.
#[rustfmt::skip]
pub const VERTICES: [Vertex; 8] = [
    // Face sul (z = 0.5)
    Vertex { position: [-0.5, -0.5,  0.5], color: PURPLE }, // 0
    Vertex { position: [ 0.5, -0.5,  0.5], color: YELLOW }, // 1
    Vertex { position: [ 0.5,  0.5,  0.5], color: PINK },   // 2
    Vertex { position: [-0.5,  0.5,  0.5], color: YELLOW }, // 3
    // Face norte (z = -0.5)
    Vertex { position: [-0.5, -0.5, -0.5], color: YELLOW }, // 4
    Vertex { position: [ 0.5, -0.5, -0.5], color: PURPLE }, // 5
    Vertex { position: [ 0.5,  0.5, -0.5], color: YELLOW }, // 6
    Vertex { position: [-0.5,  0.5, -0.5], color: PINK },   // 7
];

/// Quais cantos formam cada triângulo, em sentido anti-horário para quem vê de fora.
#[rustfmt::skip]
pub const INDICES: [u16; 36] = [
    0, 1, 2,  0, 2, 3, // sul
    5, 4, 7,  5, 7, 6, // norte
    1, 5, 6,  1, 6, 2, // leste
    4, 0, 3,  4, 3, 7, // oeste
    3, 2, 6,  3, 6, 7, // topo
    4, 5, 1,  4, 1, 0, // base
];
