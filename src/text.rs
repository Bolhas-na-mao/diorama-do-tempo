//! Os textos que descrevem um momento, iguais no desktop e no navegador.

use crate::sun::{Daylight, Moment};

/// Cada texto com o id do elemento da página onde ele aparece.
pub fn describe(moment: &Moment) -> [(&'static str, String); 11] {
    let hemisphere = if moment.latitude < 0.0 { "S" } else { "N" };
    let azimuth = moment.azimuth();

    // O nascer e o pôr, com o lado do horizonte de cada um, e quanto tempo o Sol fica no céu.
    let (sunrise, sunset, day_length) = match moment.daylight() {
        Daylight::Normal { sunrise, sunset } => {
            let at = |hour| {
                let moment = moment.at_hour(hour);
                let azimuth = moment.azimuth();
                format!("{} · {azimuth:.0}° {}", moment.clock(), compass(azimuth))
            };
            (at(sunrise), at(sunset), duration(sunset - sunrise))
        }
        Daylight::Always => ("—".to_string(), "não se põe".to_string(), "24h".to_string()),
        Daylight::Never => ("não nasce".to_string(), "—".to_string(), "0h".to_string()),
    };

    // A declinação é a latitude onde o Sol está a pino neste dia.
    let declination = moment.at_hour(12.0).declination().to_degrees();
    let declination_side = if declination < 0.0 { "S" } else { "N" };

    [
        ("date", moment.date()),
        ("clock", moment.clock()),
        (
            "latitude-text",
            format!("{} {hemisphere}", degrees(moment.latitude.abs())),
        ),
        ("tilt-text", degrees(moment.tilt)),
        ("altitude", degrees(moment.altitude())),
        ("direction", format!("{azimuth:.0}° {}", compass(azimuth))),
        ("sunrise", sunrise),
        ("sunset", sunset),
        ("day-length", day_length),
        ("shadow", shadow(moment.altitude())),
        (
            "declination",
            format!("{} {declination_side}", degrees(declination.abs())),
        ),
    ]
}

/// Horas com vírgula viram horas e minutos: 13,42 vira "13h 25min".
fn duration(hours: f32) -> String {
    let minutes = (hours * 60.0).round() as u32;
    format!("{}h {:02}min", minutes / 60, minutes % 60)
}

/// O comprimento da sombra de uma vara de 1 m em pé, com o Sol nesta altura.
fn shadow(altitude: f32) -> String {
    if altitude <= 0.0 {
        return "sem Sol".to_string();
    }
    // A vara, a sombra e o raio de Sol formam um triângulo: sombra = altura / tangente.
    // Com o Sol a pino, a tangente em f32 dá um número enorme e às vezes negativo: o max evita "-0,00".
    let length = (1.0 / altitude.to_radians().tan()).max(0.0);
    if length > 99.0 {
        return "mais de 99 m".to_string();
    }
    format!("{length:.2} m").replace('.', ",")
}

/// Um ângulo com uma casa decimal e vírgula: 23.44 vira "23,4°".
fn degrees(value: f32) -> String {
    format!("{value:.1}°").replace('.', ",")
}

/// O ponto da rosa dos ventos mais perto do azimute.
fn compass(azimuth: f32) -> &'static str {
    const POINTS: [&str; 8] = ["N", "NE", "L", "SE", "S", "SO", "O", "NO"];
    // Cada ponto cobre 45 graus, centrados nele.
    let index = ((azimuth + 22.5) / 45.0) as usize % 8;
    POINTS[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_in_hours_and_minutes() {
        assert_eq!(duration(13.42), "13h 25min");
        assert_eq!(duration(9.0), "9h 00min");
    }

    #[test]
    fn shadow_of_one_meter() {
        assert_eq!(shadow(45.0), "1,00 m");
        assert_eq!(shadow(90.0), "0,00 m");
        assert_eq!(shadow(0.2), "mais de 99 m");
        assert_eq!(shadow(-5.0), "sem Sol");
    }

    #[test]
    fn compass_points() {
        assert_eq!(compass(0.0), "N");
        assert_eq!(compass(100.0), "L");
        assert_eq!(compass(200.0), "S");
        assert_eq!(compass(350.0), "N");
    }
}
