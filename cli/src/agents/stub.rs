use crate::content::ContentFile;
use crate::context::instruction_path_text;
use crate::skills::REFERENCES_PLACEHOLDER;
use std::path::Path;

const STUB_TEMPLATE: &str = include_str!("../../assets/stub.md");
const TECH_GUIDES_PLACEHOLDER: &str = "{{KB_TECH_GUIDES}}";
const TECH_GUIDES_DIR_NAME: &str = "technology-guides";
const TOP_HEADING_PREFIX: &str = "# ";
const NO_GUIDES_LINE: &str = "- (no guides installed)";

pub fn render_stub(references_dir: &Path, knowledge: &[ContentFile]) -> String {
    let guide_lines = tech_guide_lines(references_dir, knowledge);
    let guides = if guide_lines.is_empty() {
        NO_GUIDES_LINE.to_owned()
    } else {
        guide_lines.join("\n")
    };

    STUB_TEMPLATE
        .replace(TECH_GUIDES_PLACEHOLDER, &guides)
        .replace(
            REFERENCES_PLACEHOLDER,
            &instruction_path_text(references_dir),
        )
        .trim_end()
        .to_owned()
}

pub fn unreplaced_placeholder(text: &str) -> Option<&'static str> {
    [REFERENCES_PLACEHOLDER, TECH_GUIDES_PLACEHOLDER]
        .into_iter()
        .find(|placeholder| text.contains(placeholder))
}

pub fn tech_guide_lines(references_dir: &Path, knowledge: &[ContentFile]) -> Vec<String> {
    let mut guides: Vec<&ContentFile> = knowledge
        .iter()
        .filter(|file| file.relative_path.starts_with(TECH_GUIDES_DIR_NAME))
        .collect();
    guides.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));

    guides
        .into_iter()
        .map(|guide| {
            format!(
                "- {}: {}",
                guide_title(guide),
                instruction_path_text(&references_dir.join(&guide.relative_path))
            )
        })
        .collect()
}

fn guide_title(guide: &ContentFile) -> String {
    let heading = std::str::from_utf8(&guide.bytes).ok().and_then(|text| {
        text.lines()
            .find_map(|line| line.strip_prefix(TOP_HEADING_PREFIX))
            .map(str::trim)
            .filter(|title| !title.is_empty())
    });

    match heading {
        Some(title) => title.to_owned(),
        None => guide
            .relative_path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAX_STUB_LINES: usize = 200;

    #[test]
    fn stub_is_under_200_lines_and_has_no_markers() {
        assert!(STUB_TEMPLATE.lines().count() < MAX_STUB_LINES);
        assert!(!STUB_TEMPLATE.contains("kb:start"));
        assert!(!STUB_TEMPLATE.contains("kb:end"));
    }

    #[test]
    fn template_has_tech_guides_placeholder_on_its_own_line() {
        assert!(
            STUB_TEMPLATE
                .lines()
                .any(|line| line == TECH_GUIDES_PLACEHOLDER)
        );
    }

    #[test]
    fn rendered_stub_has_no_unreplaced_placeholder() {
        let stub = render_stub(Path::new("/refs"), &[]);
        assert_eq!(unreplaced_placeholder(&stub), None);
        assert_eq!(
            unreplaced_placeholder(STUB_TEMPLATE),
            Some(REFERENCES_PLACEHOLDER)
        );
    }

    #[test]
    fn stub_without_guides_says_so() {
        let stub = render_stub(Path::new("/refs"), &[]);
        assert!(stub.contains(NO_GUIDES_LINE));
    }
}
