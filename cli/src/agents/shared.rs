use super::stub::render_stub;
use crate::content::ContentSource;
use crate::context::{AgentKind, Context};
use crate::doctor::{Finding, Findings, NOT_INSTALLED_MESSAGE};
use crate::error::AgentError;
use crate::plan::{Action, Plan};
use crate::skills::{
    SkillDiagnoseParams, SkillInstallParams, diagnose_skills, plan_skills_install,
    plan_skills_uninstall, references_dir,
};
use std::fs;
use std::io;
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

pub struct InstructionsDiagnosis {
    pub installed: bool,
    pub findings: Findings,
}

pub struct SharedDiagnoseParams<'a> {
    pub ctx: &'a Context,
    pub content: &'a dyn ContentSource,
    pub agent: AgentKind,
    pub instructions: InstructionsDiagnosis,
}

pub struct UninstallCleanup<'a> {
    pub agent: AgentKind,
    pub dirs_to_prune: &'a [PathBuf],
}

pub fn skills_dir(ctx: &Context, agent: AgentKind) -> PathBuf {
    ctx.agent_dir(agent).join(SKILLS_DIR_NAME)
}

fn written_references_dir(ctx: &Context, agent: AgentKind) -> PathBuf {
    ctx.path_for_instructions(&references_dir(&skills_dir(ctx, agent)))
}

pub fn expected_stub(ctx: &Context, content: &dyn ContentSource, agent: AgentKind) -> String {
    render_stub(
        &written_references_dir(ctx, agent),
        &content.knowledge_files(),
    )
}

pub fn plan_skills_and_stub(params: SharedInstallParams) -> Result<SharedInstall, AgentError> {
    let skills_dir = skills_dir(params.ctx, params.agent);
    let written_references_dir = written_references_dir(params.ctx, params.agent);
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

pub fn finish_diagnosis(params: SharedDiagnoseParams) -> Result<Vec<Finding>, AgentError> {
    let skills_dir = skills_dir(params.ctx, params.agent);
    let skills = params.content.skills()?;
    let any_skill_present = skills
        .iter()
        .any(|skill| fs::symlink_metadata(skills_dir.join(&skill.name)).is_ok());

    if !params.instructions.installed && !any_skill_present {
        let mut findings = Findings::new(params.agent);
        findings.fail(params.ctx.agent_dir(params.agent), NOT_INSTALLED_MESSAGE);
        return Ok(findings.into_vec());
    }

    let mut findings = params.instructions.findings;
    findings.extend(diagnose_skills(SkillDiagnoseParams {
        agent: params.agent,
        install: SkillInstallParams {
            skills_dir: &skills_dir,
            written_references_dir: &written_references_dir(params.ctx, params.agent),
            skills: &skills,
            knowledge: &params.content.knowledge_files(),
        },
    })?);
    Ok(findings.into_vec())
}

pub fn read_if_exists(path: &Path) -> Result<Option<Vec<u8>>, AgentError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(AgentError::Inspect {
            path: path.to_owned(),
            source,
        }),
    }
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
