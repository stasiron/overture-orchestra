use std::fs;
use std::path::Path;

use super::*;

fn skill(dir: &Path, folder: &str, text: &str) {
    fs::create_dir_all(dir.join(folder)).unwrap();
    fs::write(dir.join(folder).join("SKILL.md"), text).unwrap();
}

#[test]
fn reads_inline_quoted_and_folded_front_matter() {
    let s = parse_skill("---\r\nname: ponytail\r\ndescription: >\r\n  Smallest change\r\n  that works.\r\n---\r\n# Body", "x");
    assert_eq!(s.name, "ponytail");
    assert_eq!(s.description, "Smallest change that works.");
    let q = parse_skill(
        "---\nname: \"lean-build\"\ndescription: 'Build: lean'\n---\n",
        "x",
    );
    assert_eq!(
        (q.name.as_str(), q.description.as_str()),
        ("lean-build", "Build: lean")
    );
    let none = parse_skill("# no front matter", "folder-name");
    assert_eq!(
        (none.name.as_str(), none.description.as_str()),
        ("folder-name", "")
    );
}

#[test]
fn long_descriptions_are_shortened() {
    let long = format!("---\nname: a\ndescription: {}\n---\n", "word ".repeat(100));
    let d = parse_skill(&long, "a").description;
    assert!(d.ends_with('…') && d.chars().count() <= 201, "{d}");
}

#[test]
fn catalog_reads_user_and_repository_skills_per_provider() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let h = home.path();
    let p = project.path();
    skill(
        &h.join(".claude/skills"),
        "ponytail",
        "---\nname: ponytail\ndescription: lazy\n---\n",
    );
    skill(
        &p.join(".claude/skills"),
        "deploy",
        "---\nname: deploy\ndescription: ship\n---\n",
    );
    skill(
        &p.join(".claude/skills"),
        "ponytail",
        "---\nname: ponytail\ndescription: dup\n---\n",
    );
    fs::create_dir_all(p.join(".claude/skills/empty")).unwrap();
    skill(
        &h.join(".gemini/config/skills"),
        "teach",
        "---\nname: teach\ndescription: t\n---\n",
    );
    fs::write(p.join(".gitmodules"), "[submodule \"g\"]\n\tpath = game\n").unwrap();
    skill(
        &p.join("game/.agent/skills"),
        "levels",
        "---\nname: levels\n---\n",
    );

    let c = catalog(Some(h), p);
    let names = |i: usize| {
        c[i].skills
            .iter()
            .map(|s| s.name.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(c[0].provider, Provider::Claude);
    assert_eq!(names(0), ["deploy", "ponytail"]);
    assert_eq!(c[0].skills[1].description, "lazy");
    assert_eq!(names(1), ["levels", "teach"]);
    assert!(c[1].has("teach") && !c[1].has("ponytail"));
    assert!(catalog(None, Path::new("C:/missing"))
        .iter()
        .all(|p| p.skills.is_empty()));
}
