use crate::error::FrontmatterError;

const DELIMITER: &str = "---";

#[derive(Debug, PartialEq, Eq)]
pub struct Frontmatter {
    pub name: String,
    pub description: String,
}

/// Minimal parser: only single-line `key: value` pairs, no YAML dependency.
pub fn parse_frontmatter(text: &str) -> Result<Frontmatter, FrontmatterError> {
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some(DELIMITER) {
        return Err(FrontmatterError::MissingBlock);
    }

    let block: Vec<&str> = lines
        .take_while(|line| line.trim_end() != DELIMITER)
        .collect();
    if block.len() == text.lines().count() - 1 {
        return Err(FrontmatterError::MissingBlock);
    }

    Ok(Frontmatter {
        name: read_field(&block, "name")?,
        description: read_field(&block, "description")?,
    })
}

fn read_field(block: &[&str], field: &'static str) -> Result<String, FrontmatterError> {
    block
        .iter()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim() == field)
        .map(|(_, value)| unquote(value.trim()).to_string())
        .filter(|value| !value.is_empty())
        .ok_or(FrontmatterError::MissingField { field })
}

fn unquote(value: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_reads_name_and_description() {
        let text = "---\nname: kb-a\ndescription: Does things. Use when: needed.\n---\n# Body\n";
        let parsed = parse_frontmatter(text).expect("valid frontmatter");
        assert_eq!(parsed.name, "kb-a");
        assert_eq!(parsed.description, "Does things. Use when: needed.");
    }

    #[test]
    fn frontmatter_accepts_quoted_values() {
        let text = "---\nname: \"kb-a\"\ndescription: 'Quoted text'\n---\n";
        let parsed = parse_frontmatter(text).expect("valid frontmatter");
        assert_eq!(parsed.name, "kb-a");
        assert_eq!(parsed.description, "Quoted text");
    }

    #[test]
    fn frontmatter_accepts_windows_line_endings() {
        let text = "---\r\nname: kb-a\r\ndescription: Text\r\n---\r\n";
        assert!(parse_frontmatter(text).is_ok());
    }

    #[test]
    fn frontmatter_without_block_is_error() {
        assert_eq!(
            parse_frontmatter("# Just a title\n"),
            Err(FrontmatterError::MissingBlock)
        );
    }

    #[test]
    fn frontmatter_without_closing_line_is_error() {
        assert_eq!(
            parse_frontmatter("---\nname: kb-a\ndescription: Text\n"),
            Err(FrontmatterError::MissingBlock)
        );
    }

    #[test]
    fn frontmatter_missing_description_is_error() {
        assert_eq!(
            parse_frontmatter("---\nname: kb-a\n---\n"),
            Err(FrontmatterError::MissingField {
                field: "description"
            })
        );
    }
}
