//! Experimento vertical del laboratorio GPU. La unidad funcional es 1/256 de casilla.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvironmentConfig(pub u16);
impl EnvironmentConfig {
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut version = false;
        let mut percent = None;
        for (index, line) in source.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let error = || format!("Configuración de entorno inválida en línea {}", index + 1);
            let (key, value) = line.split_once('=').ok_or_else(error)?;
            match (key.trim(), value.trim()) {
                ("schema_version", "1") if !version => version = true,
                ("ceiling_height_percent", raw) if percent.is_none() => {
                    percent = Some(
                        raw.parse::<u16>()
                            .ok()
                            .filter(|p| matches!(p, 100 | 125 | 150 | 175))
                            .ok_or_else(error)?,
                    );
                }
                _ => return Err(error()),
            }
        }
        if !version {
            return Err("Falta schema_version = 1".into());
        }
        Ok(Self(percent.unwrap_or(100)))
    }

    pub fn ceiling_units(self) -> u16 {
        ((1.23_f64 * 256. * f64::from(self.0) / 100.).round()) as u16
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ceiling_profiles_are_versioned_and_restore_original() {
        let a = EnvironmentConfig::parse("schema_version=1\nceiling_height_percent=100").unwrap();
        let b = EnvironmentConfig::parse("schema_version=1\nceiling_height_percent=150").unwrap();
        let c = EnvironmentConfig::parse("schema_version=1").unwrap();
        assert_eq!(a, c);
        assert_eq!(a.ceiling_units(), 315);
        assert_eq!(b.ceiling_units(), 472);
        assert!(EnvironmentConfig::parse("schema_version=1\nceiling_height_percent=999").is_err());
    }
}
