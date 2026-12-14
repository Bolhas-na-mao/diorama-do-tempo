use glam::{Mat4, Quat, Vec3, vec3};

use crate::{
    color::rgb,
    shape::{Shape, place},
    sun::Moment,
};

/// Distância do centro da cena até o caminho do Sol. É simbólica: o Sol real está bem mais longe.
const RADIUS: f32 = 6.5;

/// Em quantos pedaços cada hora do caminho é dividida.
const STEPS_PER_HOUR: u32 = 4;

/// Dias do ano em que o Sol chega mais ao norte e mais ao sul.
const SOLSTICES: [f32; 2] = [172.0, 355.0];

/// Monta o caminho do Sol no dia e os dos solstícios.
pub fn build(moment: &Moment) -> Shape {
    let mut shape = Shape::default();

    for day in SOLSTICES {
        add_arc(&mut shape, &Moment { day, ..*moment }, 0.025, rgb(0xffffff));
    }

    let yellow = rgb(0xffc24d);
    add_arc(&mut shape, moment, 0.07, yellow);
    for hour in 0..24 {
        add_ball(&mut shape, &moment.at_hour(hour as f32), 0.18, yellow);
    }
    shape
}

/// O Sol no momento escolhido. Fica separado do caminho porque muda a cada quadro.
pub fn sun(moment: &Moment) -> Shape {
    let mut shape = Shape::default();
    add_ball(&mut shape, moment, 0.6, rgb(0xfff0b8));
    shape
}

/// Uma linha por onde o Sol passa no dia, em pedacinhos retos.
fn add_arc(shape: &mut Shape, moment: &Moment, thickness: f32, color: [f32; 3]) {
    for step in 0..24 * STEPS_PER_HOUR {
        let hour = |step: u32| step as f32 / STEPS_PER_HOUR as f32;
        let start = moment.at_hour(hour(step)).sun_direction() * RADIUS;
        let end = moment.at_hour(hour(step + 1)).sun_direction() * RADIUS;

        // Só a parte acima do horizonte.
        if start.y > 0.0 && end.y > 0.0 {
            shape.add_cylinder(between(start, end, thickness), color);
        }
    }
}

/// Uma bolinha onde o Sol está neste momento, se já nasceu.
fn add_ball(shape: &mut Shape, moment: &Moment, size: f32, color: [f32; 3]) {
    let center = moment.sun_direction() * RADIUS;
    if center.y > 0.0 {
        shape.add_sphere(place(Vec3::splat(size), center), color);
    }
}

/// Matriz que leva o cilindro de altura 1 a ligar dois pontos.
fn between(start: Vec3, end: Vec3, thickness: f32) -> Mat4 {
    let along = end - start;
    Mat4::from_scale_rotation_translation(
        vec3(thickness, along.length(), thickness),
        Quat::from_rotation_arc(Vec3::Y, along.normalize()),
        (start + end) / 2.0,
    )
}
