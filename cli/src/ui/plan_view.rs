use crate::executor::ApplyReport;
use crate::plan::{NOTE_PREFIX, Plan};
use crate::ui::Ui;

const NOTHING_TO_CHANGE: &str = "nothing to change";
const BACKUP_LABEL: &str = "backup";

pub fn plan_lines(ui: &Ui, plan: &Plan) -> Vec<String> {
    let action_lines = plan.actions().iter().map(|action| {
        format!(
            "{} {}",
            ui.accent(action.verb()),
            ui.highlight(action.target().display())
        )
    });
    action_lines.chain(note_lines(ui, plan)).collect()
}

pub fn note_lines(ui: &Ui, plan: &Plan) -> Vec<String> {
    plan.notes()
        .iter()
        .map(|note| ui.warning(format!("{NOTE_PREFIX}{note}")))
        .collect()
}

pub fn report_lines(ui: &Ui, report: &ApplyReport) -> Vec<String> {
    if report.applied.is_empty() && report.backups_created.is_empty() {
        return vec![ui.muted(NOTHING_TO_CHANGE)];
    }

    let applied_lines = report.applied.iter().map(|applied| ui.accent(applied));
    let backup_lines = report
        .backups_created
        .iter()
        .map(|backup_path| ui.item(BACKUP_LABEL, backup_path.display()));

    applied_lines.chain(backup_lines).collect()
}

impl Ui {
    pub fn print_section_start(&self, title: &str) {
        self.print(self.heading(title));
    }

    pub fn print_section_end(&self) {
        self.print("");
    }

    pub fn print_plan(&self, plan: &Plan) {
        for line in plan_lines(self, plan) {
            self.print(line);
        }
    }

    pub fn print_notes(&self, plan: &Plan) {
        for line in note_lines(self, plan) {
            self.print(line);
        }
    }

    pub fn print_report(&self, report: &ApplyReport) {
        for line in report_lines(self, report) {
            self.print(line);
        }
    }
}
