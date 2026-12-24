//! Reading `<dir>/<skill>/SKILL.md` front matter (`name`, `description`).

use std::path::PathBuf;

use super::Skill;

const MAX_DESCRIPTION: usize = 200;

fn unquote(v: &str) -> &str {
    let v = v.trim();
    v.strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .or_else(|| v.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')))
        .unwrap_or(v)
}

/// The first 200 characters of a one-line text.
pub(super) fn shorten(text: &str) -> String {
    if text.chars().count() <= MAX_DESCRIPTION {
        return text.to_string();
    }
    let cut: String = text.chars().take(MAX_DESCRIPTION).collect();
    format!("{}…", cut.trim_end())
}

/// The skill with a short description, for lists.
pub(super) fn shortened(skill: Skill) -> Skill {
    Skill {
        description: shorten(&skill.description),
        ..skill
    }
}

/// Name and one-line description from the front matter; `folder` names a skill without `name`.
pub fn parse_skill(text: &str, folder: &str) -> Skill {
    let text = text.replace('\r', "");
    let mut lines = text.lines();
    let mut fields: Vec<(String, String)> = Vec::new();
    if lines.next().map(str::trim) == Some("---") {
        for line in lines.by_ref() {
            if line.trim() == "---" {
                break;
            }
            let indented = line.starts_with(' ') || line.starts_with('\t');
            match (indented, line.split_once(':'), fields.last_mut()) {
                (true, _, Some((_, value))) => {
                    value.push(' ');
                    value.push_str(line.trim());
                }
                (false, Some((key, value)), _) => {
                    let value = unquote(value);
                    let value = if value == ">" || value == "|" || value == ">-" {
                        ""
                    } else {
                        value
                    };
                    fields.push((key.trim().to_string(), value.to_string()));
                }
                _ => {}
            }
        }
    }
    let field = |k: &str| {
        fields
            .iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.trim())
    };
    Skill {
        name: field("name")
            .filter(|n| !n.is_empty())
            .unwrap_or(folder)
            .to_string(),
        description: field("description")
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Every readable skill with its folder, in the order of `dirs`, repeated names included;
/// full descriptions.
pub(super) fn read_skills(dirs: &[PathBuf]) -> Vec<(PathBuf, Skill)> {
    let mut out = Vec::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        let mut found: Vec<_> = entries.flatten().map(|e| e.path()).collect();
        found.sort();
        for path in found {
            let Ok(text) = std::fs::read_to_string(path.join("SKILL.md")) else {
                continue;
            };
            let folder = path.file_name().map(|f| f.to_string_lossy().into_owned());
            let skill = parse_skill(&text, &folder.unwrap_or_default());
            out.push((path, skill));
        }
    }
    out
}

/// Every skill in the folders, the first one of each name wins; sorted by name.
pub fn scan_dirs(dirs: &[PathBuf]) -> Vec<Skill> {
    let mut out: Vec<Skill> = Vec::new();
    for (_, skill) in read_skills(dirs) {
        if !out.iter().any(|s| s.name == skill.name) {
            out.push(shortened(skill));
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}
