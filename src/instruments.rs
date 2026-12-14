//! Os instrumentos da bancada, desenhados em SVG: o relógio, o ano e o globo.
//!
//! Cada instrumento tem duas partes: uma função que desenha o momento e outra que
//! faz o caminho contrário, de um ponto tocado no desenho para um valor.

use crate::{
    land::LAND,
    sun::{Daylight, MONTHS, Moment},
};

/// Lado do relógio e do globo, em unidades do SVG.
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

/// Raio do globo.
const GLOBE: f32 = 60.0;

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

/// A altura de uma latitude no globo.
fn globe_y(latitude: f32) -> f32 {
    CENTER - GLOBE * latitude.to_radians().sin()
}

/// Metade da largura do globo numa latitude.
fn globe_half_width(latitude: f32) -> f32 {
    GLOBE * latitude.to_radians().cos()
}

/// Onde um lugar do planeta aparece no globo, e se ele está do lado da frente.
/// O Sol fica à direita e o planeta gira para a direita: um lugar passa pelo centro do
/// disco às 6h, chega à borda direita ao meio-dia e vai para trás à tarde.
fn on_globe(latitude: f32, longitude: f32, moment: &Moment) -> (f32, f32, bool) {
    // Quanto o lugar girou desde a frente do globo: a hora solar dele, em graus, a partir das 6h.
    let turn = ((moment.hour - 6.0) * 15.0 + longitude - moment.longitude).to_radians();
    let latitude = latitude.to_radians();

    // Em volta do centro do planeta: x para a direita, y para cima, z para quem olha.
    let x = latitude.cos() * turn.sin();
    let y = latitude.sin();
    let z = latitude.cos() * turn.cos();
    // Exatamente na borda, z deveria ser 0, mas o arredondamento pode dar um pouco menos.
    if z >= -1e-4 {
        return (CENTER + GLOBE * x, CENTER - GLOBE * y, true);
    }
    // Do lado de trás: o ponto é empurrado para a borda, onde a forma termina.
    let rim = x.hypot(y).max(1e-6);
    (CENTER + GLOBE * x / rim, CENTER - GLOBE * y / rim, false)
}

/// Os continentes no globo, como um caminho do SVG. As formas que estão todas atrás ficam de fora.
fn land(moment: &Moment) -> String {
    let mut path = String::new();
    for shape in LAND {
        let points: Vec<(f32, f32, bool)> = shape
            .iter()
            .map(|&[longitude, latitude]| on_globe(latitude, longitude, moment))
            .collect();
        if !points.iter().any(|&(_, _, front)| front) {
            continue;
        }
        for (index, (x, y, _)) in points.iter().enumerate() {
            let command = if index == 0 { 'M' } else { 'L' };
            path += &format!("{command}{x:.1} {y:.1}");
        }
        path.push('Z');
    }
    path
}

/// O planeta de lado, com o Sol à direita: os continentes, o lugar escolhido e as linhas que a
/// inclinação cria.
pub fn globe(moment: &Moment) -> String {
    // A metade escura gira com a declinação: é ela que muda ao longo do ano.
    let turn = -moment.at_hour(12.0).declination().to_degrees();
    let top = CENTER - GLOBE;
    let bottom = CENTER + GLOBE;
    let land = land(moment);
    // A noite é um pouco transparente, para os continentes aparecerem embaixo dela.
    let mut svg = format!(
        r#"<circle cx="{CENTER}" cy="{CENTER}" r="{GLOBE}" fill="var(--sun)"/>
<path d="{land}" fill="var(--land)"/>
<path d="M{CENTER} {top} A{GLOBE} {GLOBE} 0 0 0 {CENTER} {bottom} Z" fill="var(--night)" opacity="0.85" transform="rotate({turn:.2} {CENTER} {CENTER})"/>
<line x1="{CENTER}" x2="{CENTER}" y1="5" y2="143" stroke="var(--muted)" stroke-width="1.5"/>"#
    );

    // O equador, os trópicos e os círculos polares. Os quatro últimos dependem da inclinação.
    let tilt = moment.tilt;
    for (index, latitude) in [0.0, tilt, -tilt, 90.0 - tilt, tilt - 90.0]
        .iter()
        .enumerate()
    {
        let y = globe_y(*latitude);
        let half = globe_half_width(*latitude);
        let (x0, x1) = (CENTER - half, CENTER + half);
        let style = if index == 0 {
            r#"opacity="0.9""#
        } else {
            r#"opacity="0.6" stroke-dasharray="3 4""#
        };
        svg += &format!(
            r#"<line x1="{x0:.1}" x2="{x1:.1}" y1="{y:.1}" y2="{y:.1}" stroke="var(--bench)" {style}/>"#
        );
    }

    // A latitude escolhida e a alça que se arrasta.
    let y = globe_y(moment.latitude);
    let half = globe_half_width(moment.latitude);
    let (x0, x1) = (CENTER - half, CENTER + half);
    svg += &format!(
        r#"<line x1="{x0:.1}" x2="{x1:.1}" y1="{y:.1}" y2="{y:.1}" stroke="var(--bench)" stroke-width="6"/>
<line x1="{x0:.1}" x2="{x1:.1}" y1="{y:.1}" y2="{y:.1}" stroke="var(--pink)" stroke-width="3"/>
<circle cx="{x1:.1}" cy="{y:.1}" r="8" fill="var(--pink)" stroke="var(--bench)" stroke-width="3"/>"#
    );

    // O quintal, onde ele está agora: só aparece quando está do lado da frente.
    let (x, y, front) = on_globe(moment.latitude, moment.longitude, moment);
    if front {
        svg += &format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="4" fill="var(--text)" stroke="var(--bench)" stroke-width="2"/>"#
        );
    }
    svg
}

/// Quanto girar o planeta, em graus, quando o dedo anda de lado no globo.
/// Arrastar de um lado ao outro do disco dá meia volta. Arrastar para a direita leva os
/// continentes para a direita: o quintal passa a estar mais a oeste.
pub fn spin_from(dx: f32) -> f32 {
    -dx * 180.0
}

/// A latitude apontada por um toque no globo. Só a altura do toque importa.
pub fn latitude_from(y: f32) -> f32 {
    let height = (CENTER - y * DIAL) / GLOBE;
    height.clamp(-1.0, 1.0).asin().to_degrees()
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
    fn globe_draws_tropics_and_polar_circles() {
        let dashed = globe(&noon(1.0, 0.0)).matches("stroke-dasharray").count();
        assert_eq!(dashed, 4);
    }

    #[test]
    fn the_yard_turns_with_the_hour() {
        let at = |hour| Moment {
            hour,
            ..noon(1.0, 0.0)
        };
        let place = |hour| on_globe(0.0, 0.0, &at(hour));

        // Às 6h, no centro do disco; ao meio-dia, na borda do lado do Sol; às 18h, atrás.
        let (x, y, front) = place(6.0);
        assert!(front && (x - CENTER).abs() < 0.01 && (y - CENTER).abs() < 0.01);
        let (x, _, front) = place(12.0);
        assert!(front && (x - (CENTER + GLOBE)).abs() < 0.01);
        let (_, _, front) = place(18.0);
        assert!(!front);
    }

    #[test]
    fn globe_draws_the_continents() {
        assert!(globe(&noon(1.0, 0.0)).contains("fill=\"var(--land)\""));
        assert!(land(&noon(1.0, 0.0)).matches('Z').count() > 10);
    }

    #[test]
    fn dragging_right_moves_the_yard_west() {
        // Meio disco para a direita: os continentes andam um quarto de volta, e o quintal vai a oeste.
        assert_eq!(spin_from(0.5), -90.0);
    }

    #[test]
    fn globe_edges_are_the_poles() {
        assert_eq!(latitude_from(0.5), 0.0);
        assert_eq!(latitude_from(0.0), 90.0);
        assert_eq!(latitude_from(1.0), -90.0);
    }
}
