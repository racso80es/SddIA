use sddia_aduana::CapabilityKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliRequest {
    pub kind: CapabilityKind,
    pub name: String,
    pub prefer_native: bool,
    pub inputs_raw: Option<String>,
    pub inputs_file: Option<String>,
}

const KIND_FLAGS: &[(&str, CapabilityKind)] = &[
    ("--skill", CapabilityKind::Skill),
    ("--tool", CapabilityKind::Tool),
    ("--action", CapabilityKind::Action),
    ("--nft", CapabilityKind::Nft),
];

fn take_value(args: &[String], idx: &mut usize) -> Result<String, String> {
    let flag = args[*idx].as_str();
    if let Some(rest) = flag.split_once('=') {
        let (_, val) = rest;
        if val.trim().is_empty() {
            return Err(format!("{flag} requiere valor"));
        }
        return Ok(val.trim().to_string());
    }
    let next = args
        .get(*idx + 1)
        .map(|s| s.as_str())
        .unwrap_or("")
        .trim();
    if next.is_empty() || next.starts_with('-') {
        return Err(format!("{flag} requiere valor"));
    }
    *idx += 1;
    Ok(next.to_string())
}

pub fn parse_cli(args: &[String]) -> Result<CliRequest, String> {
    let mut kind: Option<CapabilityKind> = None;
    let mut name: Option<String> = None;
    let mut prefer_native = false;
    let mut inputs_raw: Option<String> = None;
    let mut inputs_file: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        let a = args[i].as_str();
        if a == "--prefer-native" {
            prefer_native = true;
            i += 1;
            continue;
        }
        if a == "--inputs" || a.starts_with("--inputs=") {
            if inputs_file.is_some() {
                return Err("--inputs y --inputs-file son mutuamente excluyentes".into());
            }
            let val = if let Some((_, rest)) = a.split_once('=') {
                rest.trim().to_string()
            } else {
                take_value(args, &mut i)?
            };
            if val.is_empty() {
                return Err("--inputs requiere JSON".into());
            }
            inputs_raw = Some(val);
            i += 1;
            continue;
        }
        if a == "--inputs-file" || a.starts_with("--inputs-file=") {
            if inputs_raw.is_some() {
                return Err("--inputs y --inputs-file son mutuamente excluyentes".into());
            }
            let val = if let Some((_, rest)) = a.split_once('=') {
                rest.trim().to_string()
            } else {
                take_value(args, &mut i)?
            };
            if val.is_empty() {
                return Err("--inputs-file requiere ruta".into());
            }
            inputs_file = Some(val);
            i += 1;
            continue;
        }
        if let Some((flag, k)) = KIND_FLAGS.iter().find(|(flag, _)| *flag == a || a.starts_with(&format!("{flag}="))) {
            if kind.is_some() {
                return Err("flags de kind mutuamente excluyentes (--skill|--tool|--action|--nft)".into());
            }
            let slug = if let Some((_, rest)) = a.split_once('=') {
                rest.trim().to_string()
            } else {
                take_value(args, &mut i)?
            };
            if slug.trim().is_empty() {
                return Err(format!("{flag} requiere slug"));
            }
            kind = Some(*k);
            name = Some(slug.trim().to_string());
            i += 1;
            continue;
        }
        if a == "--request-file" || a.starts_with("--request-file=") {
            i += 1;
            if a == "--request-file" {
                i += 1;
            }
            continue;
        }
        if a.starts_with('-') {
            return Err(format!("argumento desconocido: {a}"));
        }
        i += 1;
    }

    let kind = kind.ok_or_else(|| "Indique --skill|--tool|--action|--nft".to_string())?;
    let name = name.unwrap_or_default();
    if name.is_empty() {
        return Err("slug vacío".into());
    }

    Ok(CliRequest {
        kind,
        name,
        prefer_native,
        inputs_raw,
        inputs_file,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(parts: &[&str]) -> Vec<String> {
        std::iter::once("sddia-invoke")
            .chain(parts.iter().copied())
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn parse_skill_and_inputs() {
        let r = parse_cli(&args(&["--skill", "git-manager", "--inputs", r#"{"x":1}"#])).unwrap();
        assert_eq!(r.kind, CapabilityKind::Skill);
        assert_eq!(r.name, "git-manager");
        assert!(r.inputs_raw.is_some());
    }

    #[test]
    fn mutual_exclusion_kinds() {
        assert!(parse_cli(&args(&["--skill", "a", "--tool", "b"])).is_err());
    }

    #[test]
    fn mutual_exclusion_inputs() {
        assert!(
            parse_cli(&args(&[
                "--tool",
                "x",
                "--inputs",
                "{}",
                "--inputs-file",
                "/tmp/x.json"
            ]))
            .is_err()
        );
    }

    #[test]
    fn unknown_flag_fail_closed() {
        assert!(parse_cli(&args(&["--process", "feature"])).is_err());
    }

    #[test]
    fn prefer_native_flag() {
        let r = parse_cli(&args(&["--action", "foo", "--prefer-native"])).unwrap();
        assert!(r.prefer_native);
    }

    #[test]
    fn nft_kind_parsed() {
        let r = parse_cli(&args(&["--nft", "my-nft"])).unwrap();
        assert_eq!(r.kind, CapabilityKind::Nft);
        assert_eq!(r.name, "my-nft");
    }

    #[test]
    fn no_kind_error() {
        assert!(parse_cli(&args(&["--inputs", "{}"])).is_err());
    }
}