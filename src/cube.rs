use glam::Vec3;

// As normais: para onde cada face aponta. Eixos: x = leste, y = cima, z = sul.
const SOUTH: Vec3 = Vec3::Z;
const NORTH: Vec3 = Vec3::NEG_Z;
const EAST: Vec3 = Vec3::X;
const WEST: Vec3 = Vec3::NEG_X;
const UP: Vec3 = Vec3::Y;
const DOWN: Vec3 = Vec3::NEG_Y;

/// Posição e normal dos cantos de um cubo de lado 1. Cada face tem os seus, porque a normal é diferente.
#[rustfmt::skip]
pub const CORNERS: [(Vec3, Vec3); 24] = [
    // sul
    (Vec3::new(-0.5, -0.5,  0.5), SOUTH), // 0
    (Vec3::new( 0.5, -0.5,  0.5), SOUTH), // 1
    (Vec3::new( 0.5,  0.5,  0.5), SOUTH), // 2
    (Vec3::new(-0.5,  0.5,  0.5), SOUTH), // 3
    // norte
    (Vec3::new( 0.5, -0.5, -0.5), NORTH), // 4
    (Vec3::new(-0.5, -0.5, -0.5), NORTH), // 5
    (Vec3::new(-0.5,  0.5, -0.5), NORTH), // 6
    (Vec3::new( 0.5,  0.5, -0.5), NORTH), // 7
    // leste
    (Vec3::new( 0.5, -0.5,  0.5), EAST), // 8
    (Vec3::new( 0.5, -0.5, -0.5), EAST), // 9
    (Vec3::new( 0.5,  0.5, -0.5), EAST), // 10
    (Vec3::new( 0.5,  0.5,  0.5), EAST), // 11
    // oeste
    (Vec3::new(-0.5, -0.5, -0.5), WEST), // 12
    (Vec3::new(-0.5, -0.5,  0.5), WEST), // 13
    (Vec3::new(-0.5,  0.5,  0.5), WEST), // 14
    (Vec3::new(-0.5,  0.5, -0.5), WEST), // 15
    // topo
    (Vec3::new(-0.5,  0.5,  0.5), UP), // 16
    (Vec3::new( 0.5,  0.5,  0.5), UP), // 17
    (Vec3::new( 0.5,  0.5, -0.5), UP), // 18
    (Vec3::new(-0.5,  0.5, -0.5), UP), // 19
    // base
    (Vec3::new(-0.5, -0.5, -0.5), DOWN), // 20
    (Vec3::new( 0.5, -0.5, -0.5), DOWN), // 21
    (Vec3::new( 0.5, -0.5,  0.5), DOWN), // 22
    (Vec3::new(-0.5, -0.5,  0.5), DOWN), // 23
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
