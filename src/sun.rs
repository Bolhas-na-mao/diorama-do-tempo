use glam::Vec3;

/// Como é o dia quanto à luz do Sol.
#[derive(Debug, PartialEq)]
pub enum Daylight {
    /// O Sol nasce e se põe nestas horas.
    Normal { sunrise: f32, sunset: f32 },
    /// O Sol passa o dia inteiro acima do horizonte.
    Always,
    /// O Sol não aparece.
    Never,
}

/// Um lugar e um instante: tudo o que define onde o Sol está. Ângulos em graus.
#[derive(Clone, Copy, PartialEq)]
pub struct Moment {
    /// Dia do ano: 1 é 1º de janeiro.
    pub day: f32,
    /// Hora solar, de 0 a 24: ao meio-dia o Sol está no ponto mais alto.
    pub hour: f32,
    /// De -90 (polo sul) a 90 (polo norte).
    pub latitude: f32,
    /// Inclinação do eixo do planeta. A da Terra é 23,44.
    pub tilt: f32,
}

impl Moment {
    /// O mesmo lugar e dia, em outra hora.
    pub fn at_hour(&self, hour: f32) -> Moment {
        Moment { hour, ..*self }
    }

    /// A hora como num relógio: 14,5 vira "14:30".
    pub fn clock(&self) -> String {
        let minutes = (self.hour * 60.0) as u32;
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }

    /// O dia como numa folhinha: 345 vira "11 dez". O ano tem 365 dias.
    pub fn date(&self) -> String {
        const MONTHS: [(&str, u32); 12] = [
            ("jan", 31),
            ("fev", 28),
            ("mar", 31),
            ("abr", 30),
            ("mai", 31),
            ("jun", 30),
            ("jul", 31),
            ("ago", 31),
            ("set", 30),
            ("out", 31),
            ("nov", 30),
            ("dez", 31),
        ];
        let mut day = self.day as u32;
        for (month, length) in MONTHS {
            if day <= length {
                return format!("{day} {month}");
            }
            day -= length;
        }
        unreachable!("o ano só tem 365 dias")
    }

    /// Direção que aponta para o Sol, com comprimento 1. Eixos: x = leste, y = cima, z = sul.
    pub fn sun_direction(&self) -> Vec3 {
        // O céu gira 15 graus por hora. Antes do meio-dia, o ângulo é negativo.
        let hour_angle = ((self.hour - 12.0) * 15.0).to_radians();
        let latitude = self.latitude.to_radians();
        let declination = self.declination();

        let east = -declination.cos() * hour_angle.sin();
        let up = latitude.sin() * declination.sin()
            + latitude.cos() * declination.cos() * hour_angle.cos();
        let south = latitude.sin() * declination.cos() * hour_angle.cos()
            - latitude.cos() * declination.sin();

        Vec3::new(east, up, south)
    }

    /// Altura do Sol acima do horizonte, em graus. Negativa à noite.
    pub fn altitude(&self) -> f32 {
        self.sun_direction().y.asin().to_degrees()
    }

    /// Direção do Sol no horizonte, em graus: 0 é norte, 90 é leste.
    pub fn azimuth(&self) -> f32 {
        let sun = self.sun_direction();
        sun.x.atan2(-sun.z).to_degrees().rem_euclid(360.0)
    }

    /// Quando o Sol nasce e se põe neste dia. Conta o centro do Sol, sem o efeito da atmosfera.
    pub fn daylight(&self) -> Daylight {
        // A declinação quase não muda num dia: a do meio-dia vale para ele todo.
        let declination = self.at_hour(12.0).declination();
        let latitude = self.latitude.to_radians();

        // O ângulo horário em que o Sol cruza o horizonte, pelo seu cosseno.
        let cos_hour_angle = -latitude.tan() * declination.tan();
        if cos_hour_angle < -1.0 {
            Daylight::Always
        } else if cos_hour_angle > 1.0 {
            Daylight::Never
        } else {
            // De volta de graus para horas: 15 graus por hora.
            let half_day = cos_hour_angle.acos().to_degrees() / 15.0;
            Daylight::Normal {
                sunrise: 12.0 - half_day,
                sunset: 12.0 + half_day,
            }
        }
    }

    /// Latitude onde o Sol passa a pino neste dia, em radianos. É o que cria as estações.
    fn declination(&self) -> f32 {
        // Dias desde o início de 2026. As constantes abaixo são para esse ano.
        let days = self.day - 1.0 + self.hour / 24.0;

        // Onde o planeta está na órbita, com a correção por ela não ser um círculo perfeito.
        let anomaly = (357.282 + 0.985_600 * days).to_radians();
        let correction = 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin();
        let orbit = (280.659 + 0.985_647 * days + correction).to_radians();

        (self.tilt.to_radians().sin() * orbit.sin()).asin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EARTH_TILT: f32 = 23.44;

    /// Compara dois ângulos em graus, com folga de um décimo.
    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.1,
            "calculado: {actual}, esperado: {expected}"
        );
    }

    // Os valores esperados vêm da NOAA: https://gml.noaa.gov/grad/solcalc/

    #[test]
    fn declination_matches_noaa() {
        // (dia do ano de 2026, declinação)
        let cases = [
            (79.0, -0.01),   // 20 de março
            (172.0, 23.44),  // 21 de junho
            (266.0, -0.24),  // 23 de setembro
            (345.0, -23.01), // 11 de dezembro
            (355.0, -23.44), // 21 de dezembro
        ];
        for (day, expected) in cases {
            let moment = Moment {
                day,
                hour: 12.0,
                latitude: 0.0,
                tilt: EARTH_TILT,
            };
            assert_close(moment.declination().to_degrees(), expected);
        }
    }

    #[test]
    fn position_matches_noaa() {
        // (dia, hora solar, latitude, azimute, altura)
        let cases = [
            (79.0, 13.8765, -23.5, 306.68, 53.98),
            (172.0, 7.9702, 51.5, 97.60, 36.39),
            (266.0, 15.1277, 51.5, 233.66, 24.99),
            (345.0, 8.1138, -23.5, 101.93, 36.85),
        ];
        for (day, hour, latitude, azimuth, altitude) in cases {
            let moment = Moment {
                day,
                hour,
                latitude,
                tilt: EARTH_TILT,
            };
            assert_close(moment.azimuth(), azimuth);
            assert_close(moment.altitude(), altitude);
        }
    }

    /// Um momento qualquer, no dia e na hora dados.
    fn at(day: f32, hour: f32) -> Moment {
        Moment {
            day,
            hour,
            latitude: 0.0,
            tilt: EARTH_TILT,
        }
    }

    #[test]
    fn clock_shows_hours_and_minutes() {
        assert_eq!(at(1.0, 9.0).clock(), "09:00");
        assert_eq!(at(1.0, 14.5).clock(), "14:30");
        assert_eq!(at(1.0, 23.99).clock(), "23:59");
    }

    #[test]
    fn date_shows_day_and_month() {
        assert_eq!(at(1.0, 12.0).date(), "1 jan");
        assert_eq!(at(59.0, 12.0).date(), "28 fev");
        assert_eq!(at(60.0, 12.0).date(), "1 mar");
        assert_eq!(at(345.0, 12.0).date(), "11 dez");
        assert_eq!(at(365.0, 12.0).date(), "31 dez");
    }

    #[test]
    fn sun_is_on_the_horizon_at_sunrise_and_sunset() {
        for (day, latitude) in [(79.0, 0.0), (172.0, 51.5), (345.0, -23.44), (355.0, 60.0)] {
            let moment = Moment {
                latitude,
                ..at(day, 12.0)
            };
            let Daylight::Normal { sunrise, sunset } = moment.daylight() else {
                panic!("o Sol deveria nascer e se pôr no dia {day}, latitude {latitude}");
            };
            assert_close(moment.at_hour(sunrise).altitude(), 0.0);
            assert_close(moment.at_hour(sunset).altitude(), 0.0);
        }
    }

    #[test]
    fn polar_summer_and_winter() {
        let arctic = |day| Moment {
            latitude: 72.0,
            ..at(day, 12.0)
        };
        assert_eq!(arctic(172.0).daylight(), Daylight::Always);
        assert_eq!(arctic(355.0).daylight(), Daylight::Never);
    }

    #[test]
    fn without_tilt_there_are_no_seasons() {
        for day in [1.0, 100.0, 200.0, 300.0] {
            let moment = Moment {
                day,
                hour: 12.0,
                latitude: 0.0,
                tilt: 0.0,
            };
            assert_close(moment.declination().to_degrees(), 0.0);
        }
    }
}
