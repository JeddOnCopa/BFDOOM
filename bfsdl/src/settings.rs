//! Lectura de perfiles tipados. Formato TOML deliberadamente limitado a tablas y escalares.
use std::{
    collections::BTreeSet,
    fmt::Debug,
    path::{Path, PathBuf},
};
pub fn entries(
    text: &str,
    mut set: impl FnMut(&str, &str, &str) -> Result<(), String>,
) -> Result<(), String> {
    let mut section = "";
    let mut tables = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for (i, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let raw = raw.split('#').next().unwrap_or_default().trim();
        if raw.is_empty() {
            continue;
        }
        if let Some(name) = raw.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.'))
                || !tables.insert(name)
            {
                return Err(format!("línea {}: tabla inválida o repetida {name}", i + 1));
            }
            section = name;
            continue;
        }
        let (key, value) = raw
            .split_once('=')
            .ok_or_else(|| format!("línea {}: se esperaba clave = valor", i + 1))?;
        let (key, value) = (key.trim(), value.trim());
        let prefix = format!(
            "línea {}, [{}].{}",
            i + 1,
            if section.is_empty() { "raíz" } else { section },
            key
        );
        if !keys.insert((section, key)) {
            return Err(format!("{prefix}: clave repetida"));
        }
        set(section, key, value).map_err(|e| format!("{prefix}: {e}"))?;
    }
    if !keys.contains(&("", "schema_version")) {
        return Err("Falta schema_version = 1".into());
    }
    Ok(())
}
pub fn integer(raw: &str, min: u16, max: u16) -> Result<u16, String> {
    raw.parse::<u16>()
        .ok()
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| format!("se esperaba un entero entre {min} y {max}"))
}
pub fn decimal(raw: &str, min: f32, max: f32) -> Result<f32, String> {
    raw.parse::<f32>()
        .ok()
        .filter(|n| n.is_finite() && (min..=max).contains(n))
        .ok_or_else(|| format!("se esperaba un número finito entre {min} y {max}"))
}
pub fn schema(raw: &str) -> Result<(), String> {
    if raw == "1" {
        Ok(())
    } else {
        Err("versión incompatible, se requiere 1".into())
    }
}
#[derive(Debug)]
pub struct Loaded<T> {
    pub value: T,
    pub source: Option<PathBuf>,
}
pub fn load<T>(
    directory: &Path,
    explicit: Option<&Path>,
    file: &str,
    default: &str,
    parse: impl Fn(&str) -> Result<T, String>,
) -> std::io::Result<Loaded<T>> {
    let path = explicit
        .map(Path::to_owned)
        .unwrap_or_else(|| directory.join(file));
    let input = match std::fs::read_to_string(&path) {
        Ok(data) => Some(data),
        Err(e) if explicit.is_none() && e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(std::io::Error::new(
                e.kind(),
                format!("{}: {e}", path.display()),
            ));
        }
    };
    let value = parse(input.as_deref().unwrap_or(default)).map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!(
                "{}: {e}",
                if input.is_some() {
                    path.display().to_string()
                } else {
                    format!("perfil embebido {file}")
                }
            ),
        )
    })?;
    Ok(Loaded {
        value,
        source: input.map(|_| path),
    })
}
pub fn diagnostic<T: Debug>(label: &str, value: &Loaded<T>) -> String {
    format!(
        "{label} [{}] = {:?}",
        value
            .source
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "perfil embebido; archivo opcional ausente".into()),
        value.value
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_missing_and_invalid_profiles_do_not_fall_back() {
        let path = std::env::temp_dir().join(format!("aw-ms03-config-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        let local = path.join("profile.toml");
        let explicit = path.join("selected.toml");
        let parse = |s: &str| integer(s, 1, 10);
        let read = |selected: Option<&Path>| load(&path, selected, "profile.toml", "1", parse);
        assert_eq!(read(None).unwrap().value, 1);
        std::fs::write(&local, "2").unwrap();
        assert_eq!(read(None).unwrap().source, Some(local.clone()));
        assert!(read(Some(&explicit)).is_err());
        std::fs::write(&explicit, "3").unwrap();
        assert_eq!(read(Some(&explicit)).unwrap().value, 3);
        std::fs::write(&explicit, "invalid").unwrap();
        let error = read(Some(&explicit)).unwrap_err().to_string();
        assert!(error.contains("selected.toml"));
        assert_eq!(read(None).unwrap().value, 2);
        std::fs::remove_file(explicit).unwrap();
        std::fs::remove_file(local).unwrap();
        std::fs::remove_dir(path).unwrap();
    }
}
