use crate::context::AgentKind;
use std::path::PathBuf;
use std::process::ExitCode;

pub const OUTDATED_MESSAGE: &str = "differs from the embedded content: reinstall with `kb install`";
pub const NOT_INSTALLED_MESSAGE: &str = "not installed: run `kb install`";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Ok => "[OK]",
            Status::Warn => "[WARN]",
            Status::Fail => "[FAIL]",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub status: Status,
    pub agent: AgentKind,
    pub path: PathBuf,
    pub message: String,
}

pub struct Findings {
    agent: AgentKind,
    findings: Vec<Finding>,
}

impl Findings {
    pub fn new(agent: AgentKind) -> Findings {
        Findings {
            agent,
            findings: Vec::new(),
        }
    }

    pub fn ok(&mut self, path: impl Into<PathBuf>, message: impl Into<String>) {
        self.push(Status::Ok, path.into(), message.into());
    }

    pub fn warn(&mut self, path: impl Into<PathBuf>, message: impl Into<String>) {
        self.push(Status::Warn, path.into(), message.into());
    }

    pub fn fail(&mut self, path: impl Into<PathBuf>, message: impl Into<String>) {
        self.push(Status::Fail, path.into(), message.into());
    }

    pub fn problem_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.status != Status::Ok)
            .count()
    }

    pub fn extend(&mut self, findings: Vec<Finding>) {
        self.findings.extend(findings);
    }

    pub fn into_vec(self) -> Vec<Finding> {
        self.findings
    }

    fn push(&mut self, status: Status, path: PathBuf, message: String) {
        self.findings.push(Finding {
            status,
            agent: self.agent,
            path,
            message,
        });
    }
}

pub fn count_with_status(findings: &[Finding], status: Status) -> usize {
    findings
        .iter()
        .filter(|finding| finding.status == status)
        .count()
}

pub fn exit_code(findings: &[Finding]) -> ExitCode {
    if findings
        .iter()
        .any(|finding| finding.status == Status::Fail)
    {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn findings_with(statuses: &[Status]) -> Vec<Finding> {
        let mut findings = Findings::new(AgentKind::Claude);
        for status in statuses {
            findings.push(*status, PathBuf::from("/path"), "message".to_owned());
        }
        findings.into_vec()
    }

    #[test]
    fn exit_code_is_failure_only_with_fail_findings() {
        assert_eq!(exit_code(&[]), ExitCode::SUCCESS);
        assert_eq!(
            exit_code(&findings_with(&[Status::Ok, Status::Warn])),
            ExitCode::SUCCESS
        );
        assert_eq!(
            exit_code(&findings_with(&[Status::Ok, Status::Fail])),
            ExitCode::FAILURE
        );
    }

    #[test]
    fn problem_count_ignores_ok_findings() {
        let mut findings = Findings::new(AgentKind::Kiro);
        findings.ok("/a", "fine");
        findings.warn("/b", "old");
        findings.fail("/c", "broken");
        assert_eq!(findings.problem_count(), 2);
    }

    #[test]
    fn count_with_status_counts_each_status() {
        let findings = findings_with(&[Status::Ok, Status::Ok, Status::Fail]);
        assert_eq!(count_with_status(&findings, Status::Ok), 2);
        assert_eq!(count_with_status(&findings, Status::Warn), 0);
        assert_eq!(count_with_status(&findings, Status::Fail), 1);
    }
}
