//! Reloj civil UTC estricto (sin reloj del sistema operativo).

use crate::error::AuditKitError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UtcInstant {
    pub epoch_secs: i64,
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i32 {
    let y = y - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mi = m as i32;
    let doy = (153 * (if m > 2 { mi - 3 } else { mi + 9 }) + 2) / 5 + d as i32 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i32) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y, m as u32, d as u32)
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

pub fn parse(as_of: &str) -> Result<UtcInstant, AuditKitError> {
    let s = as_of.trim();
    if s.len() < 20 {
        return Err(AuditKitError::RequestInvalid("as_of RFC3339 inválido".into()));
    }
    let t_pos = s.find('T').ok_or_else(|| {
        AuditKitError::RequestInvalid("as_of: falta T".into())
    })?;
    let date = &s[..t_pos];
    let rest = &s[t_pos + 1..];
    let mut date_parts = date.split('-');
    let y: i32 = date_parts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| AuditKitError::RequestInvalid("as_of: año".into()))?;
    let mo: u32 = date_parts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| AuditKitError::RequestInvalid("as_of: mes".into()))?;
    let d: u32 = date_parts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| AuditKitError::RequestInvalid("as_of: día".into()))?;
    if mo < 1 || mo > 12 || d < 1 || d > days_in_month(y, mo) {
        return Err(AuditKitError::RequestInvalid("as_of: fecha civil".into()));
    }
    let (time_part, tz) = if let Some(zi) = rest.rfind('Z') {
        (&rest[..zi], 0i32)
    } else if let Some(plus) = rest.rfind('+').or_else(|| rest.rfind('-')) {
        let sign = if rest.as_bytes()[plus] == b'+' { 1 } else { -1 };
        let off = &rest[plus + 1..];
        let mut op = off.split(':');
        let oh: i32 = op.next().and_then(|p| p.parse().ok()).unwrap_or(99);
        let om: i32 = op.next().and_then(|p| p.parse().ok()).unwrap_or(0);
        if oh > 23 || om > 59 {
            return Err(AuditKitError::RequestInvalid("as_of: offset".into()));
        }
        (&rest[..plus], sign * (oh * 3600 + om * 60))
    } else {
        return Err(AuditKitError::RequestInvalid("as_of: zona".into()));
    };
    let frac_dot = time_part.find('.');
    let tp = if let Some(i) = frac_dot {
        &time_part[..i]
    } else {
        time_part
    };
    let mut tparts = tp.split(':');
    let h: u32 = tparts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| AuditKitError::RequestInvalid("as_of: hora".into()))?;
    let mi: u32 = tparts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| AuditKitError::RequestInvalid("as_of: min".into()))?;
    let se: u32 = tparts
        .next()
        .and_then(|p| p.parse().ok())
        .ok_or_else(|| AuditKitError::RequestInvalid("as_of: seg".into()))?;
    if h > 23 || mi > 59 || se > 59 {
        return Err(AuditKitError::RequestInvalid("as_of: rango hora".into()));
    }
    let day = days_from_civil(y, mo, d) as i64;
    let secs = day * 86_400 + h as i64 * 3600 + mi as i64 * 60 + se as i64 - tz as i64;
    Ok(UtcInstant { epoch_secs: secs })
}

impl UtcInstant {
    pub fn minus_days(self, days: u32) -> Self {
        Self {
            epoch_secs: self.epoch_secs - i64::from(days) * 86_400,
        }
    }

    pub fn year_month(self) -> String {
        let day = self.epoch_secs.div_euclid(86_400) as i32;
        let (y, m, _) = civil_from_days(day);
        format!("{y:04}-{m:02}")
    }

    pub fn to_rfc3339_z(self) -> String {
        let day = self.epoch_secs.div_euclid(86_400) as i32;
        let (y, mo, d) = civil_from_days(day);
        let sod = self.epoch_secs.rem_euclid(86_400);
        let h = sod / 3600;
        let mi = (sod % 3600) / 60;
        let se = sod % 60;
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{se:02}Z")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_month_from_as_of_in_utc() {
        let t = parse("2027-01-01T00:30:00+01:00").unwrap();
        assert_eq!(t.year_month(), "2026-12");
    }

    #[test]
    fn year_month_pre_1970_utc() {
        let t = parse("1969-12-31T12:00:00Z").unwrap();
        assert_eq!(t.year_month(), "1969-12");
    }
}