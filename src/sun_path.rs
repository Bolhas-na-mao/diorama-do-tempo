use std::f32::consts::TAU;

use glam::Vec3;

use crate::{
    color::rgb,
    shape::{Shape, place},
    sun::Moment,
    vertex::Vertex,
};

/// Distância do centro da cena até o caminho do Sol. É simbólica: o Sol real está bem mais longe.
/// As quinas do quintal ficam a 6,5 m do centro; o caminho passa com folga por fora.
pub const RADIUS: f32 = 9.0;

/// Em quantos pedaços a volta de um dia é dividida: 8 por hora.
const STEPS: usize = 192;

/// Quantos lados tem o tubo fino do caminho, em volta.
const SIDES: u16 = 8;

/// Quanto a cor apaga abaixo do horizonte, onde o Sol está "do outro lado do planeta".
const BELOW_HORIZON: f32 = 0.3;

/// Dias do ano em que o Sol chega mais ao norte e mais ao sul.
const SOLSTICES: [f32; 2] = [172.0, 355.0];

/// Monta o caminho do Sol no dia e os dos solstícios, cada um dando a volta inteira.
pub fn build(moment: &Moment) -> Shape {
    let mut shape = Shape::default();

    for day in SOLSTICES {
        add_loop(&mut shape, &Moment { day, ..*moment }, 0.015, rgb(0xffffff));
    }

    let yellow = rgb(0xffc24d);
    add_loop(&mut shape, moment, 0.035, yellow);
    for hour in 0..24 {
        add_ball(&mut shape, &moment.at_hour(hour as f32), 0.09, yellow);
    }
    shape
}

/// A cor de um ponto do caminho: inteira acima do horizonte, apagada abaixo dele.
fn shade(color: [f32; 3], point: Vec3) -> [f32; 3] {
    if point.y >= 0.0 {
        color
    } else {
        color.map(|channel| channel * BELOW_HORIZON)
    }
}

/// A volta do Sol num dia inteiro, de uma meia-noite à outra, como um tubo fino e liso.
/// Não é um círculo fechado: enquanto o planeta gira, ele também anda na órbita, e a
/// declinação muda um pouco. O caminho é um pedaço de espiral, e as pontas não se encontram.
fn add_loop(shape: &mut Shape, moment: &Moment, thickness: f32, color: [f32; 3]) {
    let points: Vec<Vec3> = (0..=STEPS)
        .map(|step| {
            let hour = step as f32 * 24.0 / STEPS as f32;
            moment.at_hour(hour).sun_direction() * RADIUS
        })
        .collect();

    // Com o eixo muito inclinado, o Sol pode ficar parado no polo do céu: não há volta.
    if points[0].distance(points[1]) < 1e-4 {
        return;
    }

    // Um anel de vértices em volta de cada ponto.
    let first = shape.vertices.len() as u16;
    let last = points.len() - 1;
    for (index, &point) in points.iter().enumerate() {
        // Nas pontas, falta um vizinho: usa-se o próprio ponto no lugar dele.
        let next = points[(index + 1).min(last)];
        let previous = points[index.saturating_sub(1)];

        // Três direções em ângulo reto: ao longo do caminho, para fora e para o lado.
        // O caminho fica numa esfera, então "para fora" é a direção do centro até o ponto.
        let along = (next - previous).normalize();
        let out = point.normalize();
        let side = along.cross(out);

        let color = shade(color, point);
        for corner in 0..SIDES {
            let angle = corner as f32 / SIDES as f32 * TAU;
            let normal = out * angle.cos() + side * angle.sin();
            shape.vertices.push(Vertex {
                position: (point + normal * thickness).to_array(),
                color,
                normal: normal.to_array(),
            });
        }
    }

    // Cada anel se liga ao seguinte por dois triângulos em cada lado.
    for ring in 0..STEPS as u16 {
        let next = ring + 1;
        for corner in 0..SIDES {
            let following = (corner + 1) % SIDES;
            let a = first + ring * SIDES + corner;
            let b = first + ring * SIDES + following;
            let c = first + next * SIDES + corner;
            let d = first + next * SIDES + following;
            shape.indices.extend([a, b, c, b, d, c]);
        }
    }
}

/// Uma bolinha onde o Sol está num momento, mais apagada se ele estiver abaixo do horizonte.
fn add_ball(shape: &mut Shape, moment: &Moment, size: f32, color: [f32; 3]) {
    let center = moment.sun_direction() * RADIUS;
    shape.add_sphere(place(Vec3::splat(size), center), shade(color, center));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moment(latitude: f32, tilt: f32) -> Moment {
        Moment {
            day: 172.0,
            hour: 12.0,
            latitude,
            longitude: 0.0,
            tilt,
        }
    }

    #[test]
    fn loop_has_one_ring_per_step() {
        let mut shape = Shape::default();
        add_loop(&mut shape, &moment(-23.44, 23.44), 0.03, [1.0; 3]);
        assert_eq!(shape.vertices.len(), (STEPS + 1) * SIDES as usize);
        assert_eq!(shape.indices.len(), STEPS * SIDES as usize * 6);
    }

    #[test]
    fn tiny_loop_near_the_pole_is_still_valid() {
        // Eixo deitado, no solstício: o Sol quase não sai do polo norte do céu.
        let mut shape = Shape::default();
        add_loop(&mut shape, &moment(0.0, 90.0), 0.03, [1.0; 3]);
        let finite = |vertex: &Vertex| vertex.position.iter().all(|value| value.is_finite());
        assert!(shape.vertices.iter().all(finite));
    }

    #[test]
    fn below_the_horizon_is_dimmer() {
        let color = [1.0, 0.5, 0.2];
        assert_eq!(shade(color, Vec3::Y), color);
        assert_eq!(shade(color, -Vec3::Y), [0.3, 0.15, 0.060000002]);
    }
}
