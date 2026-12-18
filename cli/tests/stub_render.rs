use kb::agents::stub::render_stub;
use kb::content::ContentFile;
use kb::context::instruction_path_text;
use std::path::{Path, PathBuf};

const REFERENCES_DIR: &str = "/home/demo/.claude/skills/kb-good-practices/references";

fn knowledge_file(relative_path: &str, text: &str) -> ContentFile {
    ContentFile {
        relative_path: PathBuf::from(relative_path),
        bytes: text.as_bytes().to_vec(),
    }
}

fn reference(relative_path: &str) -> String {
    instruction_path_text(&Path::new(REFERENCES_DIR).join(relative_path))
}

fn render(knowledge: &[ContentFile]) -> String {
    render_stub(Path::new(REFERENCES_DIR), knowledge)
}

#[test]
fn render_stub_lists_every_technology_guide_with_its_heading() {
    let knowledge = [
        knowledge_file("technology-guides/languages/rust.md", "# Rust\n\nBody"),
        knowledge_file(
            "technology-guides/languages/go.md",
            "intro\n# Go\n## Section",
        ),
    ];

    let stub = render(&knowledge);

    let go_line = format!("- Go: {}", reference("technology-guides/languages/go.md"));
    let rust_line = format!(
        "- Rust: {}",
        reference("technology-guides/languages/rust.md")
    );
    let go_position = stub.find(&go_line).expect("go guide is listed");
    let rust_position = stub.find(&rust_line).expect("rust guide is listed");
    assert!(go_position < rust_position, "guides are sorted by path");
}

#[test]
fn render_stub_uses_file_name_when_guide_has_no_heading() {
    let knowledge = [knowledge_file(
        "technology-guides/frontend/tailwindcss.md",
        "Use size-* utilities.\n## Not a top heading",
    )];

    let stub = render(&knowledge);

    assert!(stub.contains(&format!(
        "- tailwindcss: {}",
        reference("technology-guides/frontend/tailwindcss.md")
    )));
}

#[test]
fn render_stub_ignores_knowledge_outside_technology_guides() {
    let knowledge = [
        knowledge_file("standards/testing.md", "# Testing Rules"),
        knowledge_file("technology-guides/languages/rust.md", "# Rust"),
    ];

    let stub = render(&knowledge);

    assert!(!stub.contains("- Testing Rules:"));
    assert_eq!(stub.matches("- Rust: ").count(), 1);
}

#[test]
fn render_stub_leaves_no_placeholders() {
    let knowledge = [knowledge_file(
        "technology-guides/languages/rust.md",
        "# Rust",
    )];

    let stub = render(&knowledge);

    assert!(!stub.contains("{{"));
    assert!(stub.contains(&reference("standards/software-creation-standards.md")));
    assert!(stub.contains(&reference("standards/naming-conventions.md")));
    assert!(stub.contains(&reference("preferences/logical-spacing.md")));
    assert!(stub.contains(&reference("standards/performance-and-concurrency.md")));
    assert_eq!(stub, stub.trim_end(), "trailing whitespace is removed");
}
