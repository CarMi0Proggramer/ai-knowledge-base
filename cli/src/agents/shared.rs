use super::stub::render_stub;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::error::AgentError;
use crate::plan::{Action, Plan};
use crate::skills::{
    SkillInstallParams, plan_skills_install, plan_skills_uninstall, references_dir,
};
use std::fs;
use std::path::{Path, PathBuf};

const SKILLS_DIR_NAME: &str = "skills";

pub struct SharedInstallParams<'a> {
    pub ctx: &'a Context,
    pub content: &'a dyn ContentSource,
    pub agent: AgentKind,
}

pub struct SharedInstall {
    pub skills_plan: Plan,
    pub stub: String,
}

pub struct UninstallCleanup<'a> {
    pub agent: AgentKind,
    pub dirs_to_prune: &'a [PathBuf],
}

pub fn skills_dir(ctx: &Context, agent: AgentKind) -> PathBuf {
    ctx.agent_dir(agent).join(SKILLS_DIR_NAME)
}

pub fn plan_skills_and_stub(params: SharedInstallParams) -> Result<SharedInstall, AgentError> {
    let skills_dir = skills_dir(params.ctx, params.agent);
    let written_references_dir = params
        .ctx
        .path_for_instructions(&references_dir(&skills_dir));
    let knowledge = params.content.knowledge_files();

    let skills_plan = plan_skills_install(SkillInstallParams {
        skills_dir: &skills_dir,
        written_references_dir: &written_references_dir,
        skills: &params.content.skills()?,
        knowledge: &knowledge,
    })?;
    Ok(SharedInstall {
        skills_plan,
        stub: render_stub(&written_references_dir, &knowledge),
    })
}

pub fn plan_skills_removal(ctx: &Context, agent: AgentKind) -> Result<Plan, AgentError> {
    Ok(plan_skills_uninstall(&skills_dir(ctx, agent))?)
}

pub fn finish_uninstall(mut plan: Plan, cleanup: UninstallCleanup) -> Plan {
    if plan.actions().is_empty() {
        plan.note(format!(
            "{}: nothing installed by kb was found",
            cleanup.agent.name()
        ));
        return plan;
    }
    for directory in cleanup.dirs_to_prune {
        if is_real_dir(directory) {
            plan.push(Action::RemoveDirIfEmpty {
                path: directory.clone(),
            });
        }
    }
    plan
}

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir())
}
