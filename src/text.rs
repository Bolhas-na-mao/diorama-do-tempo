//! Os textos que descrevem um momento, iguais no desktop e no navegador.

use crate::sun::{Daylight, Moment};

/// Cada texto com o id do elemento da página onde ele aparece.
pub fn describe(moment: &Moment) -> [(&'static str, String); 9] {
    let hemisphere = if moment.latitude < 0.0 { "S" } else { "N" };
    let side = if moment.longitude < 0.0 { "O" } else { "L" };
    let azimuth = moment.azimuth();
    let (sunrise, sunset) = match moment.daylight() {
        Daylight::Normal { sunrise, sunset } => (
            moment.at_hour(sunrise).clock(),
            moment.at_hour(sunset).clock(),
        ),
        Daylight::Always => ("—".to_string(), "não se põe".to_string()),
        Daylight::Never => ("não nasce".to_string(), "—".to_string()),
    };
    [
        ("date", moment.date()),
        ("clock", moment.clock()),
        (
            "latitude-text",
            format!("{} {hemisphere}", degrees(moment.latitude.abs())),
        ),
        (
            "longitude-text",
            format!("{} {side}", degrees(moment.longitude.abs())),
        ),
        ("tilt-text", degrees(moment.tilt)),
        ("altitude", degrees(moment.altitude())),
        ("direction", format!("{azimuth:.0}° {}", compass(azimuth))),
        ("sunrise", sunrise),
        ("sunset", sunset),
    ]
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
    fn compass_points() {
        assert_eq!(compass(0.0), "N");
        assert_eq!(compass(100.0), "L");
        assert_eq!(compass(200.0), "S");
        assert_eq!(compass(350.0), "N");
    }
}
