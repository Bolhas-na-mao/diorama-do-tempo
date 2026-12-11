use glam::{Mat4, Vec3, vec3};

use crate::shape::Shape;

/// Monta o quintal. Uma unidade é um metro, e o chão fica em y = 0.
pub fn build() -> Shape {
    let mut yard = Shape::default();
    add_ground(&mut yard);
    add_house(&mut yard);
    add_walls(&mut yard);
    add_chair(&mut yard);
    add_tree(&mut yard);
    add_clothesline(&mut yard);
    add_water_tank(&mut yard);
    add_details(&mut yard);
    yard
}

fn add_ground(yard: &mut Shape) {
    let grass = rgb(0x7a9f5a);
    let soil = rgb(0x8a5a44);
    let cement = rgb(0xb9ab9e);

    yard.add_cube(place(vec3(9.2, 0.3, 9.2), vec3(0.0, -0.15, 0.0)), grass);
    yard.add_cube(place(vec3(9.2, 0.8, 9.2), vec3(0.0, -0.7, 0.0)), soil);
    yard.add_cube(place(vec3(3.9, 0.06, 1.5), vec3(-2.4, 0.03, 1.0)), cement);
}

fn add_house(yard: &mut Shape) {
    let blue = rgb(0xb5dcea);
    let clay = rgb(0xc9694a);
    let teal = rgb(0x5f8f8b);
    let white = rgb(0xf7f3ea);
    let glass = rgb(0x5d7a8f);

    yard.add_cube(place(vec3(3.4, 2.2, 2.3), vec3(-2.6, 1.1, 2.95)), blue);

    // O telhado é um cubo girado, com uma quina para cima, e depois esticado.
    // A metade de baixo fica escondida dentro da casa.
    let roof = place(vec3(3.38, 1.35, 2.1), vec3(-2.6, 2.2, 2.95))
        * Mat4::from_rotation_x(45_f32.to_radians());
    yard.add_cube(roof, clay);

    // Porta, janela e os dois vidros.
    yard.add_cube(place(vec3(0.75, 1.5, 0.08), vec3(-1.75, 0.78, 1.77)), teal);
    yard.add_cube(place(vec3(1.1, 0.85, 0.08), vec3(-3.3, 1.25, 1.77)), white);
    yard.add_cube(
        place(vec3(0.43, 0.68, 0.05), vec3(-3.56, 1.25, 1.72)),
        glass,
    );
    yard.add_cube(
        place(vec3(0.43, 0.68, 0.05), vec3(-3.04, 1.25, 1.72)),
        glass,
    );
}

fn add_walls(yard: &mut Shape) {
    let pink = rgb(0xe9a9d6);
    let white = rgb(0xf7f3ea);

    // Muro do sul, com o acabamento no topo.
    yard.add_cube(place(vec3(3.6, 1.35, 0.18), vec3(2.1, 0.67, 4.2)), pink);
    yard.add_cube(place(vec3(3.7, 0.1, 0.28), vec3(2.1, 1.4, 4.2)), white);

    // Muro do oeste.
    yard.add_cube(place(vec3(0.18, 1.35, 4.9), vec3(-4.2, 0.67, -0.75)), pink);
    yard.add_cube(place(vec3(0.28, 0.1, 5.0), vec3(-4.2, 1.4, -0.75)), white);
}

fn add_chair(yard: &mut Shape) {
    let white = rgb(0xf7f3ea);

    // As peças são descritas em volta da origem; esta matriz leva a cadeira ao lugar dela.
    let chair =
        Mat4::from_translation(vec3(1.5, 0.0, 1.3)) * Mat4::from_rotation_y(150_f32.to_radians());

    // Assento e pernas.
    yard.add_cube(
        chair * place(vec3(0.62, 0.06, 0.58), vec3(0.0, 0.45, 0.0)),
        white,
    );
    for x in [-0.26, 0.26] {
        for z in [-0.24, 0.24] {
            yard.add_cube(
                chair * place(vec3(0.06, 0.45, 0.06), vec3(x, 0.22, z)),
                white,
            );
        }
    }

    // Encosto: cinco ripas e uma travessa.
    for i in -2..=2 {
        let x = i as f32 * 0.125;
        yard.add_cube(
            chair * place(vec3(0.07, 0.6, 0.04), vec3(x, 0.78, -0.27)),
            white,
        );
    }
    yard.add_cube(
        chair * place(vec3(0.62, 0.08, 0.05), vec3(0.0, 1.08, -0.27)),
        white,
    );
}

fn add_tree(yard: &mut Shape) {
    let wood = rgb(0x7c553d);
    let leaf = rgb(0x4f8a4d);
    let light_leaf = rgb(0x639c50);
    let orange = rgb(0xf0a33c);

    // Tronco e um galho inclinado.
    yard.add_cylinder(place(vec3(0.42, 2.2, 0.42), vec3(3.0, 1.1, 1.7)), wood);
    let branch = Mat4::from_translation(vec3(3.3, 2.0, 1.6))
        * Mat4::from_rotation_z(-35_f32.to_radians())
        * Mat4::from_scale(vec3(0.2, 1.0, 0.2));
    yard.add_cylinder(branch, wood);

    // A copa: esferas um pouco achatadas. (centro, diâmetro, cor)
    let crown = vec3(3.0, 2.9, 1.7);
    for (center, diameter, color) in [
        (crown, 2.3, leaf),
        (vec3(3.8, 2.55, 1.4), 1.5, light_leaf),
        (vec3(2.3, 2.6, 2.1), 1.6, leaf),
        (vec3(3.2, 2.6, 2.5), 1.44, light_leaf),
        (vec3(2.8, 3.65, 1.55), 1.44, leaf),
    ] {
        let size = vec3(diameter, diameter * 0.86, diameter);
        yard.add_sphere(place(size, center), color);
    }

    // As laranjas, espalhadas pela superfície da copa.
    for i in 0..14 {
        let turn = i as f32 * 2.4;
        let height = i as f32 / 14.0 * 1.2 - 0.6;
        let out = vec3(
            turn.cos() * height.cos(),
            height.sin() * 0.86,
            turn.sin() * height.cos(),
        );
        yard.add_sphere(place(Vec3::splat(0.18), crown + out * 1.2), orange);
    }
}

fn add_clothesline(yard: &mut Shape) {
    let wood = rgb(0x7c553d);
    let white = rgb(0xf7f3ea);

    for x in [-3.5, 1.3] {
        yard.add_cylinder(place(vec3(0.11, 2.1, 0.11), vec3(x, 1.05, -2.5)), wood);
    }
    yard.add_cube(place(vec3(4.8, 0.02, 0.02), vec3(-1.1, 2.0, -2.5)), white);

    // Os panos, pendurados pela borda de cima. (x, largura, altura, cor)
    for (x, width, height, color) in [
        (-2.7, 0.85, 1.1, white),
        (-1.7, 0.62, 0.75, rgb(0xf1a7fe)),
        (-0.7, 0.75, 0.95, rgb(0xffd078)),
        (0.4, 0.6, 0.7, rgb(0x8fcbe3)),
    ] {
        let center = vec3(x, 2.0 - height / 2.0, -2.5);
        yard.add_cube(place(vec3(width, height, 0.03), center), color);
    }
}

fn add_water_tank(yard: &mut Shape) {
    let wood = rgb(0x7c553d);
    let blue = rgb(0x4b8fd1);
    let dark_blue = rgb(0x3d7dbd);

    // Uma mesa alta.
    yard.add_cube(place(vec3(1.0, 0.08, 1.0), vec3(-0.35, 2.55, 3.35)), wood);
    for x in [-0.75, 0.05] {
        for z in [2.95, 3.75] {
            yard.add_cube(place(vec3(0.09, 2.55, 0.09), vec3(x, 1.27, z)), wood);
        }
    }

    // A caixa e a tampa.
    yard.add_cylinder(place(vec3(0.9, 0.7, 0.9), vec3(-0.35, 2.94, 3.35)), blue);
    yard.add_cylinder(
        place(vec3(1.0, 0.09, 1.0), vec3(-0.35, 3.33, 3.35)),
        dark_blue,
    );
}

fn add_details(yard: &mut Shape) {
    let cement = rgb(0xb9ab9e);
    let clay = rgb(0xc9694a);
    let leaf = rgb(0x639c50);
    let red = rgb(0xe2574c);

    // Um caminho de lajotas.
    for (x, z) in [(0.1, 0.5), (0.75, 0.1), (1.45, -0.15), (2.1, -0.6)] {
        yard.add_cylinder(place(vec3(0.6, 0.05, 0.6), vec3(x, 0.025, z)), cement);
    }

    // Vasos com plantas. (x, z, diâmetro)
    for (x, z, size) in [(-0.55, 1.5, 0.42), (-0.95, 1.45, 0.3), (3.5, 3.6, 0.44)] {
        let pot = vec3(size, size * 0.8, size);
        yard.add_cylinder(place(pot, vec3(x, size * 0.4, z)), clay);
        yard.add_sphere(place(Vec3::splat(size * 1.2), vec3(x, size * 1.2, z)), leaf);
    }

    // Uma bola esquecida.
    yard.add_sphere(place(Vec3::splat(0.4), vec3(3.4, 0.2, -1.2)), red);
}

/// Matriz que dá a uma forma de lado 1 este tamanho e este centro.
fn place(size: Vec3, center: Vec3) -> Mat4 {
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
