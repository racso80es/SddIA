//! Extracción determinista de criterios v2 (DD-CRITERIA, sin regex).

use crate::dto_v2::objectives::{CriterionStatusV2, CriterionV2};
use std::collections::HashSet;

const NAME_MAX_CHARS: usize = 160;
const ERR_EMPTY: &str = "CRITERIA_EXTRACTION_EMPTY: bug-fix v2 exige AC-* o 'Criterio de cierre' en la semilla";

pub fn extract_criteria(
    process_label: &str,
    refined: &str,
    seed_name: &str,
) -> Result<Vec<CriterionV2>, String> {
  let mut seen = HashSet::new();
  let mut out = Vec::new();
  for line in refined.lines() {
    if let Some((id, name)) = parse_ac_definitoria_line(line) {
      if seen.insert(id.clone()) {
        out.push(CriterionV2 {
          id,
          name: truncate_name(name),
          status: CriterionStatusV2::Open,
        });
      }
    }
  }
  if !out.is_empty() {
    return Ok(out);
  }
  if process_label == "bug-fix" {
    if let Some(cc) = extract_criterio_de_cierre(refined) {
      return Ok(cc);
    }
    return Err(ERR_EMPTY.into());
  }
  let name = if seed_name.trim().is_empty() {
    format!("{process_label} {seed_name}").trim().to_string()
  } else {
    seed_name.trim().to_string()
  };
  let name = if name.is_empty() {
    "OBJ-1".into()
  } else {
    truncate_name(name)
  };
  Ok(vec![CriterionV2 {
    id: "OBJ-1".into(),
    name,
    status: CriterionStatusV2::Open,
  }])
}

pub fn render_objectives_v2_narrative(base_md: &str, criteria: &[CriterionV2]) -> String {
  let mut s = base_md.trim_end().to_string();
  s.push_str("\n\n## Criterios (v2)\n\n| id | nombre | estado |\n|----|--------|--------|\n");
  for c in criteria {
    let st = match c.status {
      CriterionStatusV2::Open => "open",
      CriterionStatusV2::Closed => "closed",
    };
    s.push_str(&format!(
      "| {} | {} | {} |\n",
      escape_table_cell(&c.id),
      escape_table_cell(&c.name),
      st
    ));
  }
  s
}

fn escape_table_cell(raw: &str) -> String {
  raw.replace('|', "\\|")
}

fn truncate_name(name: String) -> String {
  name.chars().take(NAME_MAX_CHARS).collect()
}

fn parse_ac_definitoria_line(line: &str) -> Option<(String, String)> {
  let trimmed = line.trim();
  if trimmed.is_empty() {
    return None;
  }
  let mut work = trimmed;
  if let Some(rest) = work.strip_prefix(|c: char| c.is_whitespace()) {
    work = rest;
  }
  if let Some((n, rest)) = parse_ordered_or_bullet(work) {
    work = rest;
    let _ = n;
  }
  work = work.trim_start();
  if work.starts_with('|') {
    work = work.trim_start_matches('|').trim();
  }
  work = work.trim_start_matches(|c: char| c == '*' || c == '_');
  let (id, sep_idx) = parse_ac_at_line_start(work)?;
  let after_id = work[sep_idx..].trim_start();
  let after_id = after_id
    .trim_start_matches(|c: char| c == '*' || c == '_')
    .trim();
  let after_id = if after_id.starts_with('(') {
    after_id
      .find(')')
      .map(|i| after_id[i + 1..].trim_start())
      .unwrap_or(after_id)
  } else {
    after_id
  };
  let after_id = after_id.trim_start_matches(|c: char| c == '*' || c == '_').trim();
  if !is_name_separator(after_id) {
    return None;
  }
  let name_part = after_id
    .trim_start_matches(|c: char| c == ':' || c == '|' || c == '—' || c == '–' || c == '-')
    .trim();
  let name = clean_table_name(name_part);
  let name = if name.is_empty() { id.clone() } else { name };
  Some((id, name))
}

fn parse_ordered_or_bullet(s: &str) -> Option<(u32, &str)> {
  let bytes = s.as_bytes();
  if matches!(bytes.first(), Some(b'-' | b'*' | b'+')) {
    return Some((0, s[1..].trim_start()));
  }
  let mut end = 0usize;
  for (i, ch) in s.char_indices() {
    if ch.is_ascii_digit() {
      end = i + ch.len_utf8();
    } else if ch == '.' && end > 0 {
      let n: u32 = s[..end].parse().ok()?;
      return Some((n, s[i + 1..].trim_start()));
    } else {
      break;
    }
  }
  None
}

fn parse_ac_at_line_start(s: &str) -> Option<(String, usize)> {
  let t = s.trim_start();
  if t.len() < 4 {
    return None;
  }
  let upper = t.to_uppercase();
  if !upper.starts_with("AC-") {
    return None;
  }
  let rest = &t[3..];
  let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
  if digits.is_empty() || digits.len() > 3 {
    return None;
  }
  let end = 3 + digits.len();
  let id = t[..end].to_string();
  Some((id, end))
}

fn is_name_separator(s: &str) -> bool {
  let t = s.trim_start();
  if t.is_empty() {
    return false;
  }
  let c = t.chars().next().unwrap();
  c == ':' || c == '|' || c == '—' || c == '–' || c == '-' || c == '.'
}

fn clean_table_name(s: &str) -> String {
  let t = s.trim();
  if t.contains('|') {
    let cell = t
      .split('|')
      .map(str::trim)
      .find(|c| !c.is_empty())
      .unwrap_or(t);
    return cell.trim_matches('*').trim().trim_matches('\\').to_string();
  }
  t.trim_matches('*').trim().to_string()
}

fn extract_criterio_de_cierre(refined: &str) -> Option<Vec<CriterionV2>> {
  let mut section: Option<(usize, usize)> = None;
  let mut level = 0u8;
  for (i, line) in refined.lines().enumerate() {
    let l = line.trim();
    if l.starts_with('#') {
      let hashes = l.chars().take_while(|c| *c == '#').count();
      let title = l[hashes..].trim().to_ascii_lowercase();
      if title.starts_with("criterio de cierre") || title.starts_with("criterios de cierre") {
        level = hashes as u8;
        let start = i + 1;
        section = Some((start, refined.lines().count()));
        continue;
      }
      if let Some((start, _end)) = section {
        if (hashes as u8) <= level {
          section = Some((start, i));
          break;
        }
      }
    }
  }
  let (start, end) = section?;
  let mut bullets = Vec::new();
  let mut prose_line: Option<String> = None;
  for line in refined.lines().skip(start).take(end.saturating_sub(start)) {
    let t = line.trim();
    if t.is_empty() {
      continue;
    }
    if let Some((_, rest)) = parse_ordered_or_bullet(t) {
      bullets.push(clean_table_name(rest));
    } else if matches!(t.as_bytes().first(), Some(b'-' | b'*' | b'+')) {
      bullets.push(clean_table_name(t[1..].trim()));
    } else if bullets.is_empty() && prose_line.is_none() {
      prose_line = Some(clean_table_name(t));
    }
  }
  if bullets.is_empty() {
    let line = prose_line?;
    return Some(vec![CriterionV2 {
      id: "CC-1".into(),
      name: truncate_name(line),
      status: CriterionStatusV2::Open,
    }]);
  }
  let mut out = Vec::new();
  for (k, name) in bullets.into_iter().enumerate() {
    out.push(CriterionV2 {
      id: format!("CC-{}", k + 1),
      name: truncate_name(name),
      status: CriterionStatusV2::Open,
    });
  }
  Some(out)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn criteria_ac_table_and_bullets_deterministic() {
    let refined = "ver AC-6 de otra feature\n| **AC-1** | Primero |\n- AC-2: Segundo\n| **AC-1** | dup |\n";
    let a = extract_criteria("feature", refined, "seed").unwrap();
    let b = extract_criteria("feature", refined, "seed").unwrap();
    assert_eq!(a, b);
    assert_eq!(a.len(), 2);
    assert_eq!(a[0].id, "AC-1");
    assert_eq!(a[0].name, "Primero");
    assert_eq!(a[1].id, "AC-2");
  }

  #[test]
  fn criteria_ac_dot_separator() {
    let c = extract_criteria("feature", "AC-1. Detalle\n", "seed").unwrap();
    assert_eq!(c[0].id, "AC-1");
    assert!(c[0].name.contains("Detalle"));
  }

  #[test]
  fn criteria_bugfix_criterio_de_cierre_cc_ids() {
    let refined = "## Criterio de cierre\n\n- Uno\n- Dos\n";
    let c = extract_criteria("bug-fix", refined, "x").unwrap();
    assert_eq!(c[0].id, "CC-1");
    assert_eq!(c[1].id, "CC-2");
  }

  #[test]
  fn criteria_bugfix_empty_is_err() {
    assert!(extract_criteria("bug-fix", "sin criterios", "x").is_err());
  }

  #[test]
  fn criteria_feature_seed_obj1() {
    let c = extract_criteria("feature", "solo texto", "mision").unwrap();
    assert_eq!(c[0].id, "OBJ-1");
    assert_eq!(c[0].name, "mision");
  }

  #[test]
  fn criteria_bold_ac_prefix_and_prose_mention_ignored() {
    let refined = "**AC-1** (D4): texto\nmención AC-99 en prosa\n";
    let c = extract_criteria("feature", refined, "seed").unwrap();
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].id, "AC-1");
    assert!(c[0].name.contains("texto"));
  }
}