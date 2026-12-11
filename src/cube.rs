use crate::vertex::Vertex;

/// Rosa do Bolhas, em valores lineares.
const PINK: [f32; 3] = [0.879, 0.386, 0.991];

// As normais: para onde cada face aponta. Eixos: x = leste, y = cima, z = sul.
const SOUTH: [f32; 3] = [0.0, 0.0, 1.0];
const NORTH: [f32; 3] = [0.0, 0.0, -1.0];
const EAST: [f32; 3] = [1.0, 0.0, 0.0];
const WEST: [f32; 3] = [-1.0, 0.0, 0.0];
const UP: [f32; 3] = [0.0, 1.0, 0.0];
const DOWN: [f32; 3] = [0.0, -1.0, 0.0];

/// Os cantos de cada face. Cada face tem os seus, porque a normal é diferente.
#[rustfmt::skip]
pub const VERTICES: [Vertex; 24] = [
    // sul
    corner([-0.5, -0.5,  0.5], SOUTH), // 0
    corner([ 0.5, -0.5,  0.5], SOUTH), // 1
    corner([ 0.5,  0.5,  0.5], SOUTH), // 2
    corner([-0.5,  0.5,  0.5], SOUTH), // 3
    // norte
    corner([ 0.5, -0.5, -0.5], NORTH), // 4
    corner([-0.5, -0.5, -0.5], NORTH), // 5
    corner([-0.5,  0.5, -0.5], NORTH), // 6
    corner([ 0.5,  0.5, -0.5], NORTH), // 7
    // leste
    corner([ 0.5, -0.5,  0.5], EAST), // 8
    corner([ 0.5, -0.5, -0.5], EAST), // 9
    corner([ 0.5,  0.5, -0.5], EAST), // 10
    corner([ 0.5,  0.5,  0.5], EAST), // 11
    // oeste
    corner([-0.5, -0.5, -0.5], WEST), // 12
    corner([-0.5, -0.5,  0.5], WEST), // 13
    corner([-0.5,  0.5,  0.5], WEST), // 14
    corner([-0.5,  0.5, -0.5], WEST), // 15
    // topo
    corner([-0.5,  0.5,  0.5], UP), // 16
    corner([ 0.5,  0.5,  0.5], UP), // 17
    corner([ 0.5,  0.5, -0.5], UP), // 18
    corner([-0.5,  0.5, -0.5], UP), // 19
    // base
    corner([-0.5, -0.5, -0.5], DOWN), // 20
    corner([ 0.5, -0.5, -0.5], DOWN), // 21
    corner([ 0.5, -0.5,  0.5], DOWN), // 22
    corner([-0.5, -0.5,  0.5], DOWN), // 23
];

/// Quais cantos formam cada triângulo, em sentido anti-horário para quem vê de fora.
#[rustfmt::skip]
pub const INDICES: [u16; 36] = [
     0,  1,  2,   0,  2,  3, // sul
     4,  5,  6,   4,  6,  7, // norte
     8,  9, 10,   8, 10, 11, // leste
    12, 13, 14,  12, 14, 15, // oeste
    16, 17, 18,  16, 18, 19, // topo
    20, 21, 22,  20, 22, 23, // base
];

/// Um canto do cubo: muda a posição e a normal, a cor é sempre a mesma.
const fn corner(position: [f32; 3], normal: [f32; 3]) -> Vertex {
    Vertex {
        position,
        color: PINK,
        normal,
    }
}
