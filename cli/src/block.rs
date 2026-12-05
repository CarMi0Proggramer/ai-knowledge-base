use thiserror::Error;

const MARKER_START: &str = "<!-- kb:start -->";
const MARKER_END: &str = "<!-- kb:end -->";

#[derive(Debug, PartialEq, Eq)]
pub struct BlockSpan {
    pub start_byte: usize,
    pub end_byte: usize,
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum BlockError {
    #[error("found `<!-- kb:start -->` without a matching `<!-- kb:end -->`")]
    UnbalancedMarkers,

    #[error("found more than one kb block in the text")]
    DuplicateBlock,

    #[error("found `<!-- kb:end -->` before `<!-- kb:start -->`")]
    EndBeforeStart,
}

pub fn find_block(text: &str) -> Result<Option<BlockSpan>, BlockError> {
    let mut start_byte: Option<usize> = None;
    let mut end_byte: Option<usize> = None;
    let mut offset = 0usize;

    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        let next_offset = offset + line.len();

        if trimmed == MARKER_START {
            if start_byte.is_some() {
                return Err(BlockError::DuplicateBlock);
            }
            if end_byte.is_some() {
                return Err(BlockError::EndBeforeStart);
            }
            start_byte = Some(offset);
        } else if trimmed == MARKER_END {
            if end_byte.is_some() {
                return Err(BlockError::DuplicateBlock);
            }
            if start_byte.is_none() {
                return Err(BlockError::EndBeforeStart);
            }
            end_byte = Some(next_offset);
        }

        offset = next_offset;
    }

    match (start_byte, end_byte) {
        (None, None) => Ok(None),
        (Some(_), None) => Err(BlockError::UnbalancedMarkers),
        (None, Some(_)) => Err(BlockError::EndBeforeStart),
        (Some(start), Some(end)) => Ok(Some(BlockSpan {
            start_byte: start,
            end_byte: end,
        })),
    }
}

pub fn render_block(block_body: &str) -> String {
    format!("{MARKER_START}\n{block_body}\n{MARKER_END}\n")
}

pub fn upsert_block(text: &str, block_body: &str) -> Result<String, BlockError> {
    let block = render_block(block_body);

    if text.is_empty() {
        return Ok(block);
    }

    match find_block(text)? {
        Some(span) => {
            let mut result = String::with_capacity(text.len());
            result.push_str(&text[..span.start_byte]);
            result.push_str(&block);
            result.push_str(&text[span.end_byte..]);
            Ok(result)
        }
        None => {
            let mut result = String::with_capacity(text.len() + block.len() + 2);
            result.push_str(text);
            if !result.ends_with('\n') {
                result.push('\n');
            }
            result.push('\n');
            result.push_str(&block);
            Ok(result)
        }
    }
}

pub fn remove_block(text: &str) -> Result<String, BlockError> {
    let span = match find_block(text)? {
        None => return Ok(text.to_owned()),
        Some(span) => span,
    };

    let before = &text[..span.start_byte];
    let after = &text[span.end_byte..];

    let trimmed_before = if before.ends_with("\n\n") {
        &before[..before.len() - 1]
    } else {
        before
    };

    let mut result = String::with_capacity(trimmed_before.len() + after.len());
    result.push_str(trimmed_before);
    result.push_str(after);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_into_empty_text_returns_only_block() {
        let result = upsert_block("", "content").unwrap();
        assert_eq!(result, "<!-- kb:start -->\ncontent\n<!-- kb:end -->\n");
    }

    #[test]
    fn upsert_appends_after_blank_line_when_text_ends_with_newline() {
        let text = "existing\n";
        let result = upsert_block(text, "content").unwrap();
        assert_eq!(
            result,
            "existing\n\n<!-- kb:start -->\ncontent\n<!-- kb:end -->\n"
        );
    }

    #[test]
    fn upsert_adds_missing_trailing_newline_before_block() {
        let text = "existing";
        let result = upsert_block(text, "content").unwrap();
        assert_eq!(
            result,
            "existing\n\n<!-- kb:start -->\ncontent\n<!-- kb:end -->\n"
        );
    }

    #[test]
    fn upsert_replaces_existing_block_in_place() {
        let text = "before\n\n<!-- kb:start -->\nold\n<!-- kb:end -->\nafter\n";
        let result = upsert_block(text, "new").unwrap();
        assert_eq!(
            result,
            "before\n\n<!-- kb:start -->\nnew\n<!-- kb:end -->\nafter\n"
        );
    }

    #[test]
    fn upsert_preserves_text_before_and_after_block() {
        let text = "header\n\n<!-- kb:start -->\nold\n<!-- kb:end -->\nfooter\n";
        let result = upsert_block(text, "new body").unwrap();
        assert!(result.starts_with("header\n"));
        assert!(result.ends_with("footer\n"));
        assert!(result.contains("new body"));
        assert!(!result.contains("old"));
    }

    #[test]
    fn upsert_twice_equals_upsert_once() {
        let text = "some content\n";
        let first = upsert_block(text, "body").unwrap();
        let second = upsert_block(&first, "body").unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn remove_deletes_block_and_preceding_blank_line() {
        let text = "content\n\n<!-- kb:start -->\nbody\n<!-- kb:end -->\n";
        let result = remove_block(text).unwrap();
        assert_eq!(result, "content\n");
    }

    #[test]
    fn remove_without_block_returns_text_unchanged() {
        let text = "just some text\n";
        let result = remove_block(text).unwrap();
        assert_eq!(result, text);
    }

    #[test]
    fn remove_after_upsert_restores_original_empty() {
        let original = "";
        let with_block = upsert_block(original, "body").unwrap();
        let restored = remove_block(&with_block).unwrap();
        assert_eq!(restored, "");
    }

    #[test]
    fn remove_after_upsert_restores_original_with_trailing_newline() {
        let original = "text\n";
        let with_block = upsert_block(original, "body").unwrap();
        let restored = remove_block(&with_block).unwrap();
        assert_eq!(restored, original);
    }

    #[test]
    fn remove_after_upsert_restores_original_without_trailing_newline() {
        let original = "text";
        let with_block = upsert_block(original, "body").unwrap();
        let restored = remove_block(&with_block).unwrap();
        assert_eq!(restored, "text\n");
    }

    #[test]
    fn remove_after_upsert_restores_original_with_text_in_between() {
        let original = "line one\nline two\n";
        let with_block = upsert_block(original, "kb body").unwrap();
        let restored = remove_block(&with_block).unwrap();
        assert_eq!(restored, original);
    }

    #[test]
    fn remove_preserves_text_after_block() {
        let text =
            "before\n\n<!-- kb:start -->\nbody\n<!-- kb:end -->\nafter line one\nafter line two\n";
        let result = remove_block(text).unwrap();
        assert_eq!(result, "before\nafter line one\nafter line two\n");
    }

    #[test]
    fn find_rejects_start_without_end() {
        let text = "text\n<!-- kb:start -->\nbody\n";
        assert_eq!(find_block(text), Err(BlockError::UnbalancedMarkers));
    }

    #[test]
    fn find_rejects_end_without_start() {
        let text = "text\n<!-- kb:end -->\n";
        assert_eq!(find_block(text), Err(BlockError::EndBeforeStart));
    }

    #[test]
    fn find_rejects_end_before_start() {
        let text = "<!-- kb:end -->\n<!-- kb:start -->\n";
        assert_eq!(find_block(text), Err(BlockError::EndBeforeStart));
    }

    #[test]
    fn find_rejects_two_blocks() {
        let text = "<!-- kb:start -->\nfirst\n<!-- kb:end -->\n<!-- kb:start -->\nsecond\n<!-- kb:end -->\n";
        assert!(matches!(find_block(text), Err(BlockError::DuplicateBlock)));
    }

    #[test]
    fn marker_inside_a_line_is_ignored() {
        let text = "some text <!-- kb:start --> more text\n";
        assert_eq!(find_block(text), Ok(None));
    }

    #[test]
    fn upsert_twice_with_crlf_block_body_equals_upsert_once() {
        let original = "# Rules\n";
        let body = "line one\r\nline two\r\n";
        let once = upsert_block(original, body).unwrap();
        let twice = upsert_block(&once, body).unwrap();
        assert_eq!(twice, once);
    }

    #[test]
    fn remove_after_upsert_restores_crlf_text() {
        let original = "# Rules\r\n\r\nKeep this.\r\n";
        let with_block = upsert_block(original, "body").unwrap();
        assert_eq!(upsert_block(&with_block, "body").unwrap(), with_block);
        assert_eq!(remove_block(&with_block).unwrap(), original);
    }
}
