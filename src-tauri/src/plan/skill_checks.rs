//! Warnings for skills a step asks for that its agent's program does not have here, and for
//! plugin levels that do not exist.

use super::model::Plan;
use crate::config::skill_rules::mode_problem;
use crate::config::AgentProfile;
use crate::skills::ProviderSkills;

pub fn check_skills(plan: &mut Plan, agents: &[AgentProfile], skills: &[ProviderSkills]) {
    let mut warnings = Vec::new();
    for step in &plan.steps {
        let problems = step.modes.iter().filter_map(|(id, l)| mode_problem(id, l));
        warnings.extend(problems.map(|p| format!("Step {}: {p}", step.id)));
        let Some(agent) = agents.iter().find(|a| a.id == step.agent_id) else {
            continue;
        };
        let group = skills.iter().find(|g| g.provider == agent.provider);
        for name in &step.skills {
            if !group.is_some_and(|g| g.has(name)) {
                warnings.push(format!(
                    "Step {}: skill \"{name}\" is not installed for {} ({:?} skills)",
                    step.id, agent.id, agent.provider
                ));
            }
        }
    }
    plan.warnings.extend(warnings);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::defaults::default_agents;
    use crate::config::Provider;
    use crate::plan::load::load_plan;
    use crate::skills::Skill;

    #[test]
    fn warns_about_skills_the_agent_does_not_have() {
        let text = r#"{"version":1,"title":"t","steps":[
            {"id":1,"title":"a","task":"t","agent":"claude-sonnet","dependsOn":[],"files":[],"skills":["ponytail","nope"]},
            {"id":2,"title":"b","task":"t","agent":"gemini-neon","dependsOn":[],"files":[],"skills":["ponytail"]}]}"#;
        let mut plan = load_plan(text, "", "t", "t.plan.json");
        assert_eq!(plan.steps[0].skills, ["ponytail", "nope"]);
        let skills = [ProviderSkills {
            provider: Provider::Claude,
            skills: vec![Skill {
                name: "ponytail".into(),
                description: String::new(),
            }],
        }];
        check_skills(&mut plan, &default_agents(), &skills);
        assert_eq!(
            plan.warnings,
            [
                "Step 1: skill \"nope\" is not installed for claude-sonnet (Claude skills)",
                "Step 2: skill \"ponytail\" is not installed for gemini-neon (Antigravity skills)"
            ]
        );
    }

    #[test]
    fn warns_about_unknown_modes_and_levels() {
        let text = r#"{"version":1,"title":"t","steps":[
            {"id":1,"title":"a","task":"t","agent":"claude-sonnet","dependsOn":[],"files":[],"modes":{"ponytail":"ultra"}},
            {"id":2,"title":"b","task":"t","agent":"claude-sonnet","dependsOn":[],"files":[],"modes":{"ponytail":"mega","nope":"full"}}]}"#;
        let mut plan = load_plan(text, "", "t", "t.plan.json");
        assert_eq!(plan.steps[0].modes["ponytail"], "ultra");
        check_skills(&mut plan, &default_agents(), &[]);
        assert!(plan.errors.is_empty());
        assert_eq!(
            plan.warnings,
            [
                "Step 2: \"nope\" has no levels",
                "Step 2: \"ponytail\" has no level \"mega\" (use off, lite, full, ultra)"
            ]
        );
    }
}
