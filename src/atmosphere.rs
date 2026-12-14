//! A atmosfera da Terra, para iluminar a cena: a cor da luz do Sol e a do céu.
//!
//! É a mesma conta do céu em `shaders/scene.wgsl`. Lá ela roda para cada pixel; aqui,
//! uma vez por momento, e o resultado vai para a GPU. Mudou uma, mude a outra.

use glam::{Vec2, Vec3};

const EARTH_RADIUS: f32 = 6360e3;
const ATMOSPHERE_RADIUS: f32 = 6420e3;
const RAYLEIGH: Vec3 = Vec3::new(5.8e-6, 13.5e-6, 33.1e-6);
const RAYLEIGH_HEIGHT: f32 = 8000.0;
const MIE: f32 = 21e-6;
const MIE_EXTINCTION: f32 = MIE * 1.1;
const MIE_HEIGHT: f32 = 1200.0;
const MIE_FORWARD: f32 = 0.76;
const SUN_INTENSITY: f32 = 30.0;
const VIEW_STEPS: u32 = 16;
const SUN_STEPS: u32 = 8;

/// O olho fica 1 m acima do chão.
const EYE: Vec3 = Vec3::new(0.0, EARTH_RADIUS + 1.0, 0.0);

/// Quanto da cor do céu vira luz ambiente na cena.
const AMBIENT_SCALE: f32 = 0.4;
/// A luz mínima, para a noite não ficar preta, como se houvesse lua.
const NIGHT_AMBIENT: Vec3 = Vec3::new(0.04, 0.05, 0.09);

/// Distância de um ponto dentro de uma esfera, centrada no meio do planeta, até a borda dela.
fn distance_to_edge(origin: Vec3, direction: Vec3, radius: f32) -> f32 {
    let b = origin.dot(direction);
    let c = origin.dot(origin) - radius * radius;
    -b + (b * b - c).sqrt()
}

/// Se o caminho de um ponto numa direção bate no chão do planeta.
fn hits_ground(origin: Vec3, direction: Vec3) -> bool {
    let b = origin.dot(direction);
    let c = origin.dot(origin) - EARTH_RADIUS * EARTH_RADIUS;
    b < 0.0 && b * b - c > 0.0
}

/// Quanto há de moléculas (x) e de partículas (y) num ponto, comparado ao nível do mar.
fn air_density(point: Vec3) -> Vec2 {
    let height = point.length() - EARTH_RADIUS;
    Vec2::new(
        (-height / RAYLEIGH_HEIGHT).exp(),
        (-height / MIE_HEIGHT).exp(),
    )
}

/// Quanto ar há de um ponto até a borda da atmosfera, numa direção.
fn air_along(point: Vec3, direction: Vec3) -> Vec2 {
    let step = distance_to_edge(point, direction, ATMOSPHERE_RADIUS) / SUN_STEPS as f32;
    (0..SUN_STEPS)
        .map(|i| air_density(point + direction * (i as f32 + 0.5) * step) * step)
        .sum()
}

/// Quanto de cada cor sobra depois de atravessar o ar.
fn transmittance(air: Vec2) -> Vec3 {
    let optical_depth = RAYLEIGH * air.x + Vec3::splat(MIE_EXTINCTION * air.y);
    (-optical_depth).exp()
}

/// A luz do Sol que chega ao chão, antes do balanço de branco. Zero com o Sol abaixo do horizonte.
fn raw_sunlight(to_sun: Vec3) -> Vec3 {
    if hits_ground(EYE, to_sun) {
        return Vec3::ZERO;
    }
    transmittance(air_along(EYE, to_sun))
}

/// A luz que o ar desvia para o olho, vinda de uma direção do céu.
fn sky_light(direction: Vec3, to_sun: Vec3) -> Vec3 {
    let step = distance_to_edge(EYE, direction, ATMOSPHERE_RADIUS) / VIEW_STEPS as f32;
    let mut rayleigh_light = Vec3::ZERO;
    let mut mie_light = Vec3::ZERO;
    let mut air_to_eye = Vec2::ZERO;
    for i in 0..VIEW_STEPS {
        let point = EYE + direction * (i as f32 + 0.5) * step;
        let air = air_density(point) * step;
        air_to_eye += air;
        if hits_ground(point, to_sun) {
            continue;
        }
        let reaches_eye = transmittance(air_along(point, to_sun) + air_to_eye);
        rayleigh_light += air.x * reaches_eye;
        mie_light += air.y * reaches_eye;
    }

    let cos_angle = direction.dot(to_sun);
    let rayleigh_phase = 3.0 / (16.0 * std::f32::consts::PI) * (1.0 + cos_angle * cos_angle);
    let g = MIE_FORWARD;
    let mie_phase = 3.0 / (8.0 * std::f32::consts::PI)
        * ((1.0 - g * g) * (1.0 + cos_angle * cos_angle))
        / ((2.0 + g * g) * (1.0 + g * g - 2.0 * g * cos_angle).powf(1.5));

    SUN_INTENSITY * (rayleigh_phase * RAYLEIGH * rayleigh_light + mie_phase * MIE * mie_light)
}

/// Como uma câmera faz: a luz do Sol a pino conta como branca, e o resto se mede por ela.
fn white_balance(light: Vec3) -> Vec3 {
    light / raw_sunlight(Vec3::Y)
}

/// A cor da luz direta do Sol no quintal: branca ao meio-dia, laranja no fim da tarde.
pub fn sunlight(to_sun: Vec3) -> Vec3 {
    white_balance(raw_sunlight(to_sun))
}

/// O olhar mais baixo que o céu mostra, como seno da altura. Igual ao LOWEST_VIEW do shader.
const LOWEST_VIEW: f32 = 0.1;

/// A cor média do horizonte em volta, sem balanço de branco, como o céu do shader.
/// É para onde o céu abaixo do horizonte se apaga: igual de todos os lados.
pub fn horizon(to_sun: Vec3) -> Vec3 {
    let along = (1.0 - LOWEST_VIEW * LOWEST_VIEW).sqrt();
    let sky: Vec3 = (0..8)
        .map(|i| {
            let azimuth = (i as f32 * 45.0).to_radians();
            let direction = Vec3::new(along * azimuth.sin(), LOWEST_VIEW, along * azimuth.cos());
            sky_light(direction, to_sun)
        })
        .sum();
    sky / 8.0
}

/// A luz que vem do céu inteiro: o que ilumina as sombras.
pub fn ambient(to_sun: Vec3) -> Vec3 {
    // Uma amostra do céu: o alto e seis direções a 20 graus do horizonte.
    let low = 20_f32.to_radians();
    let around = (0..6).map(|i| {
        let azimuth = (i as f32 * 60.0).to_radians();
        Vec3::new(
            low.cos() * azimuth.sin(),
            low.sin(),
            low.cos() * azimuth.cos(),
        )
    });
    let directions: Vec<Vec3> = std::iter::once(Vec3::Y).chain(around).collect();

    let sky: Vec3 = directions.iter().map(|&d| sky_light(d, to_sun)).sum();
    let average = sky / directions.len() as f32;
    white_balance(average) * AMBIENT_SCALE + NIGHT_AMBIENT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A direção do Sol a uma altura dada, em graus, vindo do leste.
    fn sun_at(altitude: f32) -> Vec3 {
        let altitude = altitude.to_radians();
        Vec3::new(altitude.cos(), altitude.sin(), 0.0)
    }

    #[test]
    fn noon_sun_is_white() {
        let light = sunlight(Vec3::Y);
        assert!((light - Vec3::ONE).abs().max_element() < 1e-4);
    }

    #[test]
    fn low_sun_is_orange() {
        let light = sunlight(sun_at(5.0));
        assert!(light.x > light.y && light.y > light.z);
        assert!(light.z < 0.3 * light.x);
    }

    #[test]
    fn no_sun_below_the_horizon() {
        assert_eq!(sunlight(sun_at(-2.0)), Vec3::ZERO);
    }

    #[test]
    fn day_sky_is_blue() {
        let sky = ambient(sun_at(45.0));
        assert!(sky.z > sky.y && sky.y > sky.x);
    }

    #[test]
    fn horizon_is_dark_at_night_and_bright_by_day() {
        assert!(horizon(sun_at(-30.0)).max_element() < 1e-3);
        assert!(horizon(sun_at(45.0)).min_element() > 0.1);
    }

    #[test]
    fn night_keeps_only_the_minimum_light() {
        let night = ambient(sun_at(-30.0));
        assert!((night - NIGHT_AMBIENT).abs().max_element() < 1e-3);
    }
}
