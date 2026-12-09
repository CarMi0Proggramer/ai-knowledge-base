use crate::error::ContextError;
use std::path::{Path, PathBuf};

pub const HOME_VARIABLE: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
const CLAUDE_DIR_NAME: &str = ".claude";
const KIRO_DIR_NAME: &str = ".kiro";
const GEMINI_DIR_NAME: &str = ".gemini";
const ANTIGRAVITY_GLOBAL_SUBDIR: &str = "config";
const ANTIGRAVITY_PROJECT_DIR_NAME: &str = ".agents";
const CLAUDE_INSTRUCTIONS_FILE: &str = "CLAUDE.md";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Global,
    Project,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentKind {
    Claude,
    Kiro,
    Antigravity,
}

impl AgentKind {
    pub const ALL: [AgentKind; 3] = [AgentKind::Claude, AgentKind::Kiro, AgentKind::Antigravity];

    pub fn name(self) -> &'static str {
        match self {
            AgentKind::Claude => "claude",
            AgentKind::Kiro => "kiro",
            AgentKind::Antigravity => "antigravity",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            AgentKind::Claude => "Claude",
            AgentKind::Kiro => "Kiro",
            AgentKind::Antigravity => "Antigravity",
        }
    }
}

pub struct ContextParams {
    pub home: PathBuf,
    pub project_dir: PathBuf,
    pub scope: Scope,
}

pub struct EnvOverrides {
    pub scope: Scope,
    pub project_dir: Option<PathBuf>,
}

#[derive(Debug)]
pub struct Context {
    pub home: PathBuf,
    pub project_dir: PathBuf,
    pub scope: Scope,
}

impl Context {
    pub fn new(params: ContextParams) -> Context {
        Context {
            home: params.home,
            project_dir: params.project_dir,
            scope: params.scope,
        }
    }

    pub fn from_env(overrides: EnvOverrides) -> Result<Context, ContextError> {
        let home = read_home()?;
        let project_dir = match overrides.project_dir {
            Some(project_dir) => project_dir,
            None => std::env::current_dir()
                .map_err(|source| ContextError::CurrentDirUnavailable { source })?,
        };

        Ok(Context::new(ContextParams {
            home,
            project_dir,
            scope: overrides.scope,
        }))
    }

    pub fn claude_dir(&self) -> PathBuf {
        self.scope_root().join(CLAUDE_DIR_NAME)
    }

    pub fn kiro_dir(&self) -> PathBuf {
        self.scope_root().join(KIRO_DIR_NAME)
    }

    pub fn antigravity_dir(&self) -> PathBuf {
        match self.scope {
            Scope::Global => self
                .home
                .join(GEMINI_DIR_NAME)
                .join(ANTIGRAVITY_GLOBAL_SUBDIR),
            Scope::Project => self.project_dir.join(ANTIGRAVITY_PROJECT_DIR_NAME),
        }
    }

    pub fn antigravity_global_root(&self) -> Option<PathBuf> {
        match self.scope {
            Scope::Global => Some(self.home.join(GEMINI_DIR_NAME)),
            Scope::Project => None,
        }
    }

    pub fn claude_md_path(&self) -> PathBuf {
        match self.scope {
            Scope::Global => self.claude_dir().join(CLAUDE_INSTRUCTIONS_FILE),
            Scope::Project => self.project_dir.join(CLAUDE_INSTRUCTIONS_FILE),
        }
    }

    pub fn agent_dir(&self, agent: AgentKind) -> PathBuf {
        match agent {
            AgentKind::Claude => self.claude_dir(),
            AgentKind::Kiro => self.kiro_dir(),
            AgentKind::Antigravity => self.antigravity_dir(),
        }
    }

    pub fn path_for_instructions(&self, path: &Path) -> PathBuf {
        match self.scope {
            Scope::Global => path.to_owned(),
            Scope::Project => path
                .strip_prefix(&self.project_dir)
                .unwrap_or(path)
                .to_owned(),
        }
    }

    fn scope_root(&self) -> &PathBuf {
        match self.scope {
            Scope::Global => &self.home,
            Scope::Project => &self.project_dir,
        }
    }
}

pub fn instruction_path_text(path: &Path) -> String {
    let text = path.display().to_string();
    if cfg!(windows) {
        text.replace('\\', "/")
    } else {
        text
    }
}

fn read_home() -> Result<PathBuf, ContextError> {
    let home = std::env::var_os(HOME_VARIABLE).ok_or(ContextError::HomeNotSet {
        variable: HOME_VARIABLE,
    })?;

    if home.is_empty() {
        return Err(ContextError::HomeEmpty {
            variable: HOME_VARIABLE,
        });
    }

    Ok(PathBuf::from(home))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context_for(scope: Scope) -> Context {
        Context::new(ContextParams {
            home: PathBuf::from("/home/demo"),
            project_dir: PathBuf::from("/work/project"),
            scope,
        })
    }

    #[test]
    fn claude_dir_global_is_home_dot_claude() {
        assert_eq!(
            context_for(Scope::Global).claude_dir(),
            PathBuf::from("/home/demo").join(".claude")
        );
    }

    #[test]
    fn claude_dir_project_is_project_dot_claude() {
        assert_eq!(
            context_for(Scope::Project).claude_dir(),
            PathBuf::from("/work/project").join(".claude")
        );
    }

    #[test]
    fn kiro_dir_global_is_home_dot_kiro() {
        assert_eq!(
            context_for(Scope::Global).kiro_dir(),
            PathBuf::from("/home/demo").join(".kiro")
        );
    }

    #[test]
    fn kiro_dir_project_is_project_dot_kiro() {
        assert_eq!(
            context_for(Scope::Project).kiro_dir(),
            PathBuf::from("/work/project").join(".kiro")
        );
    }

    #[test]
    fn antigravity_dir_global_is_home_dot_gemini_config() {
        assert_eq!(
            context_for(Scope::Global).antigravity_dir(),
            PathBuf::from("/home/demo").join(".gemini").join("config")
        );
    }

    #[test]
    fn antigravity_dir_project_is_project_dot_agents() {
        assert_eq!(
            context_for(Scope::Project).antigravity_dir(),
            PathBuf::from("/work/project").join(".agents")
        );
    }

    #[test]
    fn antigravity_global_root_is_only_present_in_global_scope() {
        assert_eq!(
            context_for(Scope::Global).antigravity_global_root(),
            Some(PathBuf::from("/home/demo").join(".gemini"))
        );
        assert_eq!(context_for(Scope::Project).antigravity_global_root(), None);
    }

    #[test]
    fn claude_md_path_global_is_inside_dot_claude() {
        assert_eq!(
            context_for(Scope::Global).claude_md_path(),
            PathBuf::from("/home/demo")
                .join(".claude")
                .join("CLAUDE.md")
        );
    }

    #[test]
    fn claude_md_path_project_is_project_root() {
        assert_eq!(
            context_for(Scope::Project).claude_md_path(),
            PathBuf::from("/work/project").join("CLAUDE.md")
        );
    }

    #[test]
    fn path_for_instructions_global_stays_absolute() {
        let context = context_for(Scope::Global);
        let references = context.claude_dir().join("skills");
        assert_eq!(context.path_for_instructions(&references), references);
    }

    #[test]
    fn path_for_instructions_project_is_relative_to_project_dir() {
        let context = context_for(Scope::Project);
        let references = context.claude_dir().join("skills");
        assert_eq!(
            context.path_for_instructions(&references),
            PathBuf::from(".claude").join("skills")
        );
    }

    #[test]
    fn instruction_path_text_joins_components_with_forward_slashes() {
        let path = PathBuf::from(".claude").join("skills").join("kb-a");
        assert_eq!(instruction_path_text(&path), ".claude/skills/kb-a");
    }

    #[cfg(windows)]
    #[test]
    fn instruction_path_text_converts_windows_separators() {
        let path = Path::new(r"C:\Users\demo\.claude\skills");
        assert_eq!(instruction_path_text(path), "C:/Users/demo/.claude/skills");
    }

    #[cfg(unix)]
    #[test]
    fn instruction_path_text_keeps_backslash_in_unix_file_names() {
        let path = Path::new(r"/home/demo/odd\name");
        assert_eq!(instruction_path_text(path), r"/home/demo/odd\name");
    }
}
