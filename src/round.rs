use std::f32::consts::{PI, TAU};

use glam::{Vec3, vec3};

/// Em quantos lados uma volta é dividida. Mais lados, mais redondo.
const SIDES: u16 = 16;

/// Em quantas faixas a esfera é dividida, de cima a baixo.
const RINGS: u16 = 8;

/// Uma forma antes de ganhar cor e lugar: posições, normais e triângulos.
#[derive(Default)]
pub struct Solid {
    pub corners: Vec<(Vec3, Vec3)>,
    pub indices: Vec<u16>,
}

/// Um cilindro de pé, com diâmetro e altura 1.
pub fn cylinder() -> Solid {
    let mut solid = Solid::default();

    // A lateral: dois cantos por lado, um embaixo e um em cima.
    for side in 0..=SIDES {
        let out = around(side);
        let bottom = out * 0.5 - Vec3::Y * 0.5;
        solid.corners.push((bottom, out));
        solid.corners.push((bottom + Vec3::Y, out));
    }
    for side in 0..SIDES {
        let bottom = side * 2;
        let top = bottom + 1;
        let next_bottom = bottom + 2;
        let next_top = bottom + 3;
        solid.indices.extend([next_bottom, bottom, top]);
        solid.indices.extend([next_bottom, top, next_top]);
    }

    // As tampas: um leque de triângulos em volta do centro.
    for normal in [Vec3::Y, Vec3::NEG_Y] {
        let center = solid.corners.len() as u16;
        solid.corners.push((normal * 0.5, normal));
        for side in 0..=SIDES {
            solid
                .corners
                .push((around(side) * 0.5 + normal * 0.5, normal));
        }
        for side in 0..SIDES {
            let current = center + 1 + side;
            let next = current + 1;
            // Vistas de fora, as duas tampas giram em sentidos opostos.
            if normal == Vec3::Y {
                solid.indices.extend([center, next, current]);
            } else {
                solid.indices.extend([center, current, next]);
            }
        }
    }

    solid
}

/// Uma esfera de diâmetro 1.
pub fn sphere() -> Solid {
    let mut solid = Solid::default();

    for ring in 0..=RINGS {
        // De 0, no topo, a meia-volta, na base.
        let angle = ring as f32 / RINGS as f32 * PI;
        for side in 0..=SIDES {
            let out = around(side) * angle.sin() + Vec3::Y * angle.cos();
            solid.corners.push((out * 0.5, out));
        }
    }

    // Cada quadradinho entre duas faixas vira dois triângulos.
    let row = SIDES + 1;
    for ring in 0..RINGS {
        for side in 0..SIDES {
            let top = ring * row + side;
            let next_top = top + 1;
            let bottom = top + row;
            let next_bottom = bottom + 1;
            solid.indices.extend([next_bottom, bottom, top]);
            solid.indices.extend([next_bottom, top, next_top]);
        }
    }

    solid
}

/// Direção que aponta do centro para um dos lados da volta.
fn around(side: u16) -> Vec3 {
    let angle = side as f32 / SIDES as f32 * TAU;
    vec3(angle.cos(), 0.0, angle.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um triângulo virado do avesso some da tela, por causa do back-face culling.
    #[test]
    fn triangles_face_outward() {
        for solid in [cylinder(), sphere()] {
            for triangle in solid.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| solid.corners[triangle[i] as usize]);
                let face = (b.0 - a.0).cross(c.0 - a.0);
                // Nos polos da esfera, alguns triângulos não têm área.
                if face.length() > 1e-6 {
                    assert!(face.dot(a.1 + b.1 + c.1) > 0.0);
                }
            }
        }
    }
}
