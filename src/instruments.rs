//! Os instrumentos da bancada, desenhados em SVG: o relógio, o ano e o globo.
//!
//! Cada instrumento tem duas partes: uma função que desenha o momento e outra que
//! faz o caminho contrário, de um ponto tocado no desenho para um valor.

use crate::{
    land::LAND,
    sun::{Daylight, MONTHS, Moment},
};

/// Lado do relógio, em unidades do SVG.
pub const DIAL: f32 = 148.0;
const CENTER: f32 = DIAL / 2.0;

/// Raio do anel do relógio.
const RING: f32 = 56.0;

/// Altura do gráfico do ano, sem os nomes dos meses.
const CHART: f32 = 82.0;
/// Altura do gráfico do ano, com os nomes dos meses.
pub const YEAR_HEIGHT: f32 = 104.0;
/// Margem dos lados do gráfico do ano.
const PAD: f32 = 8.0;

/// O ponto do relógio na hora dada, a uma distância do centro. O meio-dia fica em cima.
fn on_clock(hour: f32, radius: f32) -> (f32, f32) {
    let angle = ((hour - 12.0) * 15.0).to_radians();
    (CENTER + radius * angle.sin(), CENTER - radius * angle.cos())
}

/// Um anel inteiro em volta do relógio.
fn full_ring(color: &str) -> String {
    format!(
        r#"<circle cx="{CENTER}" cy="{CENTER}" r="{RING}" fill="none" stroke="{color}" stroke-width="13"/>"#
    )
}

/// O relógio de 24 horas: a parte amarela do anel é o dia, e a azul, a noite.
pub fn clock(moment: &Moment) -> String {
    let mut svg = full_ring("var(--night)");

    match moment.daylight() {
        Daylight::Always => svg += &full_ring("var(--sun)"),
        Daylight::Never => {}
        Daylight::Normal { sunrise, sunset } => {
            let (x0, y0) = on_clock(sunrise, RING);
            let (x1, y1) = on_clock(sunset, RING);
            // Um arco de mais de meia volta precisa avisar o SVG.
            let large = if sunset - sunrise > 12.0 { 1 } else { 0 };
            svg += &format!(
                r#"<path d="M{x0:.1} {y0:.1} A{RING} {RING} 0 {large} 1 {x1:.1} {y1:.1}" fill="none" stroke="var(--sun)" stroke-width="13"/>"#
            );
        }
    }

    // Um risco por hora, mais comprido a cada 6 horas.
    for hour in 0..24 {
        let inner = if hour % 6 == 0 { 43.0 } else { 45.0 };
        let (x0, y0) = on_clock(hour as f32, inner);
        let (x1, y1) = on_clock(hour as f32, 47.0);
        svg += &format!(
            r#"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="var(--muted)"/>"#
        );
    }
    for hour in [0, 6, 12, 18] {
        let (x, y) = on_clock(hour as f32, 33.0);
        let y = y + 4.0;
        svg += &format!(r#"<text x="{x:.1}" y="{y:.1}" text-anchor="middle">{hour}</text>"#);
    }

    // O ponteiro e a alça que se arrasta.
    let (hx, hy) = on_clock(moment.hour, 22.0);
    let (x, y) = on_clock(moment.hour, RING);
    svg += &format!(
        r#"<line x1="{CENTER}" y1="{CENTER}" x2="{hx:.1}" y2="{hy:.1}" stroke="var(--pink)" stroke-width="2"/>
<circle cx="{CENTER}" cy="{CENTER}" r="3" fill="var(--pink)"/>
<circle cx="{x:.1}" cy="{y:.1}" r="10" fill="var(--pink)" stroke="var(--bench)" stroke-width="3"/>"#
    );
    svg
}

/// A hora apontada por um toque no relógio. A posição vai de 0 a 1 nos dois eixos.
pub fn hour_from(x: f32, y: f32) -> f32 {
    let dx = x * DIAL - CENTER;
    let dy = y * DIAL - CENTER;
    // O mesmo ângulo de on_clock, ao contrário: zero em cima, crescendo no sentido do relógio.
    let angle = dx.atan2(-dy).to_degrees();
    (12.0 + angle / 15.0).rem_euclid(24.0)
}

/// Onde o dia fica no gráfico do ano, para uma largura dada.
fn year_x(day: f32, width: f32) -> f32 {
    PAD + (day - 1.0) / 364.0 * (width - 2.0 * PAD)
}

/// Onde a hora fica no gráfico do ano: meia-noite em cima, meio-dia no meio.
fn year_y(hour: f32) -> f32 {
    hour / 24.0 * CHART
}

/// O ano inteiro: a faixa amarela mostra, para cada dia, as horas com Sol.
pub fn year(moment: &Moment, width: f32) -> String {
    // O contorno da faixa: os nasceres da esquerda para a direita, e os pores de volta.
    let mut sunrises = Vec::new();
    let mut sunsets = Vec::new();
    for day in (1..=365).step_by(4) {
        let day = day as f32;
        let (sunrise, sunset) = match (Moment { day, ..*moment }).daylight() {
            Daylight::Normal { sunrise, sunset } => (sunrise, sunset),
            Daylight::Always => (0.0, 24.0),
            Daylight::Never => (12.0, 12.0),
        };
        let x = year_x(day, width);
        sunrises.push(format!("{x:.1},{:.1}", year_y(sunrise)));
        sunsets.push(format!("{x:.1},{:.1}", year_y(sunset)));
    }
    sunsets.reverse();
    let outline = [sunrises, sunsets].concat().join(" ");

    let inner = width - 2.0 * PAD;
    let mut svg = format!(
        r#"<rect x="{PAD}" width="{inner}" height="{CHART}" fill="var(--night)"/>
<polygon points="{outline}" fill="var(--sun)"/>"#
    );

    // Uma divisão e um nome para cada mês. Numa tela estreita, só a inicial.
    let mut first_day = 1.0;
    for (index, (month, length)) in MONTHS.iter().enumerate() {
        let x = year_x(first_day, width);
        if index > 0 {
            svg += &format!(
                r#"<line x1="{x:.1}" x2="{x:.1}" y1="0" y2="{CHART}" stroke="var(--bench)" opacity="0.35"/>"#
            );
        }
        let middle = year_x(first_day + *length as f32 / 2.0, width);
        let name = if width < 320.0 { &month[..1] } else { month };
        let label_y = YEAR_HEIGHT - 6.0;
        svg +=
            &format!(r#"<text x="{middle:.1}" y="{label_y}" text-anchor="middle">{name}</text>"#);
        first_day += *length as f32;
    }

    // O dia escolhido e, nele, a hora.
    let x = year_x(moment.day, width);
    let y = year_y(moment.hour).clamp(8.0, CHART - 8.0);
    svg += &format!(
        r#"<line x1="{x:.1}" x2="{x:.1}" y1="0" y2="{CHART}" stroke="var(--bench)" stroke-width="3"/>
<circle cx="{x:.1}" cy="{y:.1}" r="8" fill="var(--pink)" stroke="var(--bench)" stroke-width="3"/>"#
    );
    svg
}

/// O dia apontado por um toque no gráfico do ano, que tem a largura dada.
pub fn day_from(x: f32, width: f32) -> f32 {
    let along = (x * width - PAD) / (width - 2.0 * PAD);
    (along.clamp(0.0, 1.0) * 364.0).round() + 1.0
}

/// Margem dos lados do mapa, onde ficam as setas da latitude.
const MAP_PAD: f32 = 10.0;

/// A altura do mapa para uma largura dada: o mapa tem o dobro da largura pela altura,
/// porque a longitude vai de -180 a 180 e a latitude, de -90 a 90.
pub fn map_height(width: f32) -> f32 {
    (width - 2.0 * MAP_PAD) / 2.0
}

/// Onde um lugar fica no mapa: a longitude vira x, e a latitude, y. Norte em cima.
fn on_map(latitude: f32, longitude: f32, width: f32) -> (f32, f32) {
    let inner = width - 2.0 * MAP_PAD;
    let x = MAP_PAD + (longitude + 180.0) / 360.0 * inner;
    let y = (90.0 - latitude) / 180.0 * map_height(width);
    (x, y)
}

/// A latitude onde dia e noite se encontram numa longitude, em graus.
fn terminator(longitude: f32, moment: &Moment) -> f32 {
    // A hora solar naquela longitude, e o ângulo horário do Sol lá.
    let hour = moment.hour + (longitude - moment.longitude) / 15.0;
    let hour_angle = ((hour - 12.0) * 15.0).to_radians();
    // Sem declinação nenhuma a conta divide por zero: um fio de declinação resolve.
    let declination = moment.at_hour(12.0).declination();
    let declination = if declination.abs() < 1e-4 {
        1e-4
    } else {
        declination
    };
    // É onde a altura do Sol vale zero: sen(lat) sen(dec) + cos(lat) cos(dec) cos(H) = 0.
    (-hour_angle.cos() / declination.tan()).atan().to_degrees()
}

/// O mapa-múndi: os continentes, a noite por cima, a latitude escolhida e o quintal.
pub fn map(moment: &Moment, width: f32) -> String {
    let height = map_height(width);
    let inner = width - 2.0 * MAP_PAD;
    let (left, right) = (MAP_PAD, MAP_PAD + inner);

    // Os continentes, num caminho só do SVG.
    let mut land = String::new();
    for shape in LAND {
        for (index, &[longitude, latitude]) in shape.iter().enumerate() {
            let (x, y) = on_map(latitude, longitude, width);
            let command = if index == 0 { 'M' } else { 'L' };
            land += &format!("{command}{x:.1} {y:.1}");
        }
        land.push('Z');
    }

    // A noite: a curva onde dia e noite se encontram, fechada pelo polo que está no escuro.
    // Com o Sol ao norte do equador, o polo sul fica sem Sol, e vice-versa.
    let declination = moment.at_hour(12.0).declination();
    let dark_pole = if declination > 0.0 { -90.0 } else { 90.0 };
    let mut night = String::new();
    for step in 0..=180 {
        let longitude = -180.0 + step as f32 * 2.0;
        let (x, y) = on_map(terminator(longitude, moment), longitude, width);
        let command = if step == 0 { 'M' } else { 'L' };
        night += &format!("{command}{x:.1} {y:.1}");
    }
    let (_, pole_y) = on_map(dark_pole, 0.0, width);
    night += &format!("L{right:.1} {pole_y:.1}L{left:.1} {pole_y:.1}Z");

    let mut svg = format!(
        r#"<rect x="{left}" width="{inner}" height="{height}" fill="var(--sun)"/>
<path d="{land}" fill="var(--land)"/>
<path d="{night}" fill="var(--night)" opacity="0.85"/>"#
    );

    // O equador, os trópicos e os círculos polares. Os quatro últimos dependem da inclinação.
    let tilt = moment.tilt;
    for (index, latitude) in [0.0, tilt, -tilt, 90.0 - tilt, tilt - 90.0]
        .iter()
        .enumerate()
    {
        let (_, y) = on_map(*latitude, 0.0, width);
        let style = if index == 0 {
            r#"opacity="0.9""#
        } else {
            r#"opacity="0.6" stroke-dasharray="3 4""#
        };
        svg += &format!(
            r#"<line x1="{left}" x2="{right:.1}" y1="{y:.1}" y2="{y:.1}" stroke="var(--bench)" {style}/>"#
        );
    }

    // A latitude escolhida, com uma seta de cada lado para arrastar, e o quintal nela.
    let (yard_x, y) = on_map(moment.latitude, moment.longitude, width);
    let (top, bottom) = (y - 6.0, y + 6.0);
    let outside = width - 1.0;
    svg += &format!(
        r#"<line x1="{left}" x2="{right:.1}" y1="{y:.1}" y2="{y:.1}" stroke="var(--pink)" stroke-width="2"/>
<path d="M1 {top:.1}L{left} {y:.1}L1 {bottom:.1}Z" fill="var(--pink)"/>
<path d="M{outside:.1} {top:.1}L{right:.1} {y:.1}L{outside:.1} {bottom:.1}Z" fill="var(--pink)"/>
<circle cx="{yard_x:.1}" cy="{y:.1}" r="3.5" fill="var(--text)" stroke="var(--bench)" stroke-width="1.5"/>"#
    );
    svg
}

/// Lado do desenho do planeta, em unidades do SVG.
pub const PLANET_BOX: f32 = 100.0;

/// O planeta de lado: o plano da órbita na horizontal, o eixo inclinado e o equador.
/// O arco mostra o ângulo entre o eixo e a vertical: é a inclinação.
pub fn planet(moment: &Moment) -> String {
    let center = PLANET_BOX / 2.0;
    let radius = 24.0;
    let tilt = moment.tilt;

    // O eixo passa um pouco para fora do planeta; o equador fica dentro dele.
    let (axis_top, axis_bottom) = (center - 40.0, center + 40.0);
    let (equator_left, equator_right) = (center - radius, center + radius);

    // O arco do ângulo vai da vertical até o eixo, a 34 unidades do centro.
    let reach = 34.0;
    let (arc_x, arc_y) = (
        center + reach * tilt.to_radians().sin(),
        center - reach * tilt.to_radians().cos(),
    );
    let vertical_top = center - reach;

    format!(
        r#"<line x1="2" x2="98" y1="{center}" y2="{center}" stroke="var(--muted)" stroke-dasharray="3 4" opacity="0.6"/>
<line x1="{center}" x2="{center}" y1="{axis_top}" y2="{center}" stroke="var(--muted)" stroke-dasharray="2 3" opacity="0.6"/>
<path d="M{center} {vertical_top} A{reach} {reach} 0 0 1 {arc_x:.1} {arc_y:.1}" fill="none" stroke="var(--pink)" stroke-width="1.5"/>
<circle cx="{center}" cy="{center}" r="{radius}" fill="var(--land)"/>
<g transform="rotate({tilt:.2} {center} {center})">
<line x1="{equator_left}" x2="{equator_right}" y1="{center}" y2="{center}" stroke="var(--bench)" stroke-width="1.5"/>
<line x1="{center}" x2="{center}" y1="{axis_top}" y2="{axis_bottom}" stroke="var(--pink)" stroke-width="2.5"/>
</g>"#
    )
}

/// A latitude apontada por um toque no mapa. Só a altura do toque importa.
pub fn latitude_from(y: f32) -> f32 {
    (90.0 - y * 180.0).clamp(-90.0, 90.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_points_back_to_their_hours() {
        assert_eq!(hour_from(0.5, 0.0), 12.0);
        assert_eq!(hour_from(1.0, 0.5), 18.0);
        assert_eq!(hour_from(0.0, 0.5), 6.0);
        // Embaixo é meia-noite, que o relógio chama de 0.
        assert_eq!(hour_from(0.5, 1.0) % 24.0, 0.0);
    }

    #[test]
    fn year_edges_are_first_and_last_day() {
        assert_eq!(day_from(0.0, 400.0), 1.0);
        assert_eq!(day_from(1.0, 400.0), 365.0);
    }

    /// O meio-dia num dia e numa latitude, com a inclinação da Terra.
    fn noon(day: f32, latitude: f32) -> Moment {
        Moment {
            day,
            hour: 12.0,
            latitude,
            longitude: 0.0,
            tilt: 23.44,
        }
    }

    #[test]
    fn clock_shows_polar_day_and_night() {
        assert!(clock(&noon(172.0, 72.0)).contains("var(--sun)"));
        assert!(!clock(&noon(355.0, 72.0)).contains("var(--sun)"));
    }

    #[test]
    fn narrow_year_shows_initials() {
        assert!(year(&noon(1.0, 0.0), 300.0).contains(">j<"));
        assert!(year(&noon(1.0, 0.0), 400.0).contains(">jan<"));
    }

    #[test]
    fn map_puts_the_poles_at_the_edges() {
        assert_eq!(latitude_from(0.0), 90.0);
        assert_eq!(latitude_from(0.5), 0.0);
        assert_eq!(latitude_from(1.0), -90.0);
    }

    #[test]
    fn noon_is_day_and_midnight_is_night() {
        // Em dezembro, o Sol está ao sul. Ao meio-dia, o dia vai até perto do polo norte;
        // do outro lado do planeta, à meia-noite, a noite desce até perto do polo sul.
        let moment = Moment {
            longitude: 0.0,
            ..noon(355.0, 0.0)
        };
        assert!(terminator(0.0, &moment) > 60.0);
        assert!(terminator(180.0, &moment) < -60.0);
    }

    #[test]
    fn planet_leans_by_the_tilt() {
        assert!(planet(&noon(1.0, 0.0)).contains("rotate(23.44 "));
        let upright = Moment {
            tilt: 0.0,
            ..noon(1.0, 0.0)
        };
        assert!(planet(&upright).contains("rotate(0.00 "));
    }

    #[test]
    fn map_draws_land_night_and_latitude() {
        let svg = map(&noon(1.0, -23.44), 340.0);
        assert!(svg.contains("var(--land)"));
        assert!(svg.contains("var(--night)"));
        assert_eq!(svg.matches("fill=\"var(--pink)\"").count(), 2);
    }
}
