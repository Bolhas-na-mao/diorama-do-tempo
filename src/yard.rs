use glam::{Mat4, Vec3, vec3};

use crate::shape::Shape;

/// Monta o quintal. Uma unidade é um metro, e o chão fica em y = 0.
pub fn build() -> Shape {
    let mut yard = Shape::default();
    add_ground(&mut yard);
    add_house(&mut yard);
    add_walls(&mut yard);
    add_chair(&mut yard);
    yard
}

fn add_ground(yard: &mut Shape) {
    let grass = rgb(0x7a9f5a);
    let soil = rgb(0x8a5a44);
    let cement = rgb(0xb9ab9e);

    yard.add_cube(block(vec3(9.2, 0.3, 9.2), vec3(0.0, -0.15, 0.0)), grass);
    yard.add_cube(block(vec3(9.2, 0.8, 9.2), vec3(0.0, -0.7, 0.0)), soil);
    yard.add_cube(block(vec3(3.9, 0.06, 1.5), vec3(-2.4, 0.03, 1.0)), cement);
}

fn add_house(yard: &mut Shape) {
    let blue = rgb(0xb5dcea);
    let clay = rgb(0xc9694a);
    let teal = rgb(0x5f8f8b);
    let white = rgb(0xf7f3ea);
    let glass = rgb(0x5d7a8f);

    yard.add_cube(block(vec3(3.4, 2.2, 2.3), vec3(-2.6, 1.1, 2.95)), blue);

    // O telhado é um cubo girado, com uma quina para cima, e depois esticado.
    // A metade de baixo fica escondida dentro da casa.
    let roof = block(vec3(3.38, 1.35, 2.1), vec3(-2.6, 2.2, 2.95))
        * Mat4::from_rotation_x(45_f32.to_radians());
    yard.add_cube(roof, clay);

    // Porta, janela e os dois vidros.
    yard.add_cube(block(vec3(0.75, 1.5, 0.08), vec3(-1.75, 0.78, 1.77)), teal);
    yard.add_cube(block(vec3(1.1, 0.85, 0.08), vec3(-3.3, 1.25, 1.77)), white);
    yard.add_cube(
        block(vec3(0.43, 0.68, 0.05), vec3(-3.56, 1.25, 1.72)),
        glass,
    );
    yard.add_cube(
        block(vec3(0.43, 0.68, 0.05), vec3(-3.04, 1.25, 1.72)),
        glass,
    );
}

fn add_walls(yard: &mut Shape) {
    let pink = rgb(0xe9a9d6);
    let white = rgb(0xf7f3ea);

    // Muro do sul, com o acabamento no topo.
    yard.add_cube(block(vec3(3.6, 1.35, 0.18), vec3(2.1, 0.67, 4.2)), pink);
    yard.add_cube(block(vec3(3.7, 0.1, 0.28), vec3(2.1, 1.4, 4.2)), white);

    // Muro do oeste.
    yard.add_cube(block(vec3(0.18, 1.35, 4.9), vec3(-4.2, 0.67, -0.75)), pink);
    yard.add_cube(block(vec3(0.28, 0.1, 5.0), vec3(-4.2, 1.4, -0.75)), white);
}

fn add_chair(yard: &mut Shape) {
    let white = rgb(0xf7f3ea);

    // As peças são descritas em volta da origem; esta matriz leva a cadeira ao lugar dela.
    let chair =
        Mat4::from_translation(vec3(1.5, 0.0, 1.3)) * Mat4::from_rotation_y(150_f32.to_radians());

    // Assento e pernas.
    yard.add_cube(
        chair * block(vec3(0.62, 0.06, 0.58), vec3(0.0, 0.45, 0.0)),
        white,
    );
    for x in [-0.26, 0.26] {
        for z in [-0.24, 0.24] {
            yard.add_cube(
                chair * block(vec3(0.06, 0.45, 0.06), vec3(x, 0.22, z)),
                white,
            );
        }
    }

    // Encosto: cinco ripas e uma travessa.
    for i in -2..=2 {
        let x = i as f32 * 0.125;
        yard.add_cube(
            chair * block(vec3(0.07, 0.6, 0.04), vec3(x, 0.78, -0.27)),
            white,
        );
    }
    yard.add_cube(
        chair * block(vec3(0.62, 0.08, 0.05), vec3(0.0, 1.08, -0.27)),
        white,
    );
}

/// Matriz que transforma o cubo de lado 1 num bloco com este tamanho e centro.
fn block(size: Vec3, center: Vec3) -> Mat4 {
    Mat4::from_translation(center) * Mat4::from_scale(size)
}

/// Converte uma cor hexadecimal, como 0xF1A7FE, para os valores lineares da GPU.
fn rgb(hex: u32) -> [f32; 3] {
    let channel = |shift: u32| {
        let value = (hex >> shift) & 0xFF;
        (value as f32 / 255.0).powf(2.2)
    };
    [channel(16), channel(8), channel(0)]
}
