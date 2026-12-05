use crate::doctor::{Finding, Status, count_with_status};
use crate::ui::Ui;

const STATUS_SEPARATOR: &str = " ";
const COLUMN_SEPARATOR: &str = "  ";

struct ColumnWidths {
    status: usize,
    agent: usize,
    path: usize,
}

pub fn render_report(ui: &Ui, findings: &[Finding]) -> String {
    let widths = column_widths(findings);
    let mut lines: Vec<String> = findings
        .iter()
        .map(|finding| finding_line(ui, finding, &widths))
        .collect();
    lines.push(String::new());
    lines.push(summary_line(findings));
    lines.join("\n")
}

fn column_widths(findings: &[Finding]) -> ColumnWidths {
    let widest = |width_of: fn(&Finding) -> usize| findings.iter().map(width_of).max();
    ColumnWidths {
        status: Status::Warn.label().len(),
        agent: widest(|finding| finding.agent.name().len()).unwrap_or(0),
        path: widest(|finding| path_text(finding).chars().count()).unwrap_or(0),
    }
}

fn finding_line(ui: &Ui, finding: &Finding, widths: &ColumnWidths) -> String {
    let status = pad(finding.status.label(), widths.status);
    let status = match finding.status {
        Status::Ok => ui.accent(status),
        Status::Warn => ui.warning(status),
        Status::Fail => ui.failure(status),
    };
    format!(
        "{status}{STATUS_SEPARATOR}{}{COLUMN_SEPARATOR}{}{COLUMN_SEPARATOR}{}",
        pad(finding.agent.name(), widths.agent),
        ui.highlight(pad(&path_text(finding), widths.path)),
        finding.message
    )
}

fn summary_line(findings: &[Finding]) -> String {
    format!(
        "total: {} OK, {} WARN, {} FAIL",
        count_with_status(findings, Status::Ok),
        count_with_status(findings, Status::Warn),
        count_with_status(findings, Status::Fail)
    )
}

fn path_text(finding: &Finding) -> String {
    finding.path.display().to_string()
}

fn pad(text: &str, width: usize) -> String {
    format!("{text:<width$}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::AgentKind;
    use crate::doctor::Findings;
    use crate::ui::OutputMode;
    use crate::ui::theme::ColorDepth;

    const ESCAPE_CHARACTER: char = '\u{1b}';

    fn sample_findings() -> Vec<Finding> {
        let mut claude = Findings::new(AgentKind::Claude);
        claude.ok("/home/.claude/CLAUDE.md", "kb block present");
        claude.warn("/home/.claude/skills/kb-a", "outdated");
        let mut kiro = Findings::new(AgentKind::Kiro);
        kiro.fail("/k", "missing");
        let mut all = claude.into_vec();
        all.extend(kiro.into_vec());
        all
    }

    #[test]
    fn render_report_aligns_columns_and_counts_totals() {
        let ui = Ui::new(OutputMode::Plain, ColorDepth::TrueColor);
        let report = render_report(&ui, &sample_findings());
        let expected = [
            "[OK]   claude  /home/.claude/CLAUDE.md    kb block present",
            "[WARN] claude  /home/.claude/skills/kb-a  outdated",
            "[FAIL] kiro    /k                         missing",
            "",
            "total: 1 OK, 1 WARN, 1 FAIL",
        ]
        .join("\n");
        assert_eq!(report, expected);
    }

    #[test]
    fn render_report_plain_mode_has_no_escape_codes() {
        let ui = Ui::new(OutputMode::Plain, ColorDepth::TrueColor);
        assert!(!render_report(&ui, &sample_findings()).contains(ESCAPE_CHARACTER));
    }

    #[test]
    fn render_report_styled_mode_colors_status_and_path() {
        let ui = Ui::new(OutputMode::Styled, ColorDepth::TrueColor);
        let report = render_report(&ui, &sample_findings());
        assert!(report.contains(&ui.failure("[FAIL]")));
        assert!(report.contains(&ui.warning("[WARN]")));
        assert!(report.contains(&ui.accent("[OK]  ")));
    }
}
