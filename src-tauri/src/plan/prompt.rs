//! The one-line prompt a task agent starts with (template from the config).

pub struct PromptVars<'a> {
    pub step: u32,
    pub plan_path: &'a str,
    pub plan_title: &'a str,
    pub project_name: &'a str,
    pub branch: &'a str,
    pub skills: &'a [String],
    pub mode_sentences: &'a [String],
}

/// " Użyj skilli: `a`, `b`." or "" when the step names none.
fn skills_sentence(skills: &[String]) -> String {
    if skills.is_empty() {
        return String::new();
    }
    let names: Vec<String> = skills.iter().map(|s| format!("`{s}`")).collect();
    format!(" Użyj skilli: {}.", names.join(", "))
}

pub fn fill_task_prompt(template: &str, v: &PromptVars) -> String {
    let mut out = template
        .replace("{step}", &v.step.to_string())
        .replace("{plan_path}", v.plan_path)
        .replace("{plan_title}", v.plan_title)
        .replace("{project_name}", v.project_name)
        .replace("{branch}", v.branch)
        .replace("{skills}", &skills_sentence(v.skills));
    for sentence in v.mode_sentences {
        out.push(' ');
        out.push_str(sentence);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::TASK_PROMPT_TEMPLATE;

    #[test]
    fn fills_the_task_prompt() {
        let v = PromptVars {
            step: 3,
            plan_path: "C:/wt/.tasks/a.plan.json",
            plan_title: "Login",
            project_name: "PG",
            branch: "2o/a/step-3",
            skills: &["ponytail".into(), "lean-build".into()],
            mode_sentences: &[],
        };
        let p = fill_task_prompt(TASK_PROMPT_TEMPLATE, &v);
        assert!(p.starts_with(
            "Wykonaj krok 3 z planu C:/wt/.tasks/a.plan.json (\"Login\", projekt PG)"
        ));
        assert!(p.contains("na gałęzi 2o/a/step-3"));
        assert!(p.contains("\"done\": true"));
        assert!(p.ends_with("worktree. Użyj skilli: `ponytail`, `lean-build`."));
        let none = fill_task_prompt(TASK_PROMPT_TEMPLATE, &PromptVars { skills: &[], ..v });
        assert!(none.ends_with("Nie zmieniaj plików poza swoim worktree."));
        let mode = ["Przez całe zadanie stosuj skill `ponytail`, poziom ultra.".into()];
        let with_mode = fill_task_prompt(
            TASK_PROMPT_TEMPLATE,
            &PromptVars {
                skills: &[],
                mode_sentences: &mode,
                ..v
            },
        );
        assert!(with_mode.ends_with(
            "Nie zmieniaj plików poza swoim worktree. Przez całe zadanie stosuj skill `ponytail`, poziom ultra."
        ));
    }
}
