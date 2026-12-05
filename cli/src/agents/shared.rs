use super::stub::render_stub;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::error::AgentError;
use crate::plan::Plan;
use crate::skills::{SkillInstallParams, plan_skills_install, references_dir};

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

pub fn plan_skills_and_stub(params: SharedInstallParams) -> Result<SharedInstall, AgentError> {
    let skills_dir = params.ctx.agent_dir(params.agent).join(SKILLS_DIR_NAME);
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
