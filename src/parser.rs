use crate::language::Language;
use crate::stats::Stats;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn parse_file(path: &Path, language: Language) -> std::io::Result<Stats> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut stats = Stats::default();
    stats.files = 1;

    let single_line_comments = language.single_line_comments();
    let multi_line_comments = language.multi_line_comments();

    let mut in_multiline_comment: Option<(&'static str, &'static str)> = None;

    for line_result in reader.lines() {
        let line = match line_result {
            Ok(l) => l,
            Err(_) => {
                // If it's not valid UTF-8, just return what we have (or skip)
                // For simplicity we just return early.
                break;
            }
        };

        let trimmed = line.trim();

        if trimmed.is_empty() {
            stats.blank += 1;
            continue;
        }

        let mut is_comment = false;

        if let Some((_, end)) = in_multiline_comment {
            if let Some(end_idx) = trimmed.find(end) {
                in_multiline_comment = None;
                // Check if there is code after the multiline comment ends
                if trimmed[end_idx + end.len()..].trim().is_empty() {
                    is_comment = true;
                }
            } else {
                is_comment = true;
            }
        } else {
            // Check single line comments
            let mut is_single_line = false;
            for start in &single_line_comments {
                if trimmed.starts_with(start) {
                    is_single_line = true;
                    break;
                }
            }

            if is_single_line {
                is_comment = true;
            } else {
                // Check multiline comments start
                for (start, end) in &multi_line_comments {
                    if trimmed.starts_with(start) {
                        if let Some(end_idx) = trimmed.find(end) {
                            // Starts and ends on same line
                            // If the end marker is not the exact start marker (e.g. """ ends on same line)
                            // or if it's past the start.
                            if end_idx >= start.len() && trimmed[end_idx + end.len()..].trim().is_empty() {
                                is_comment = true;
                                break;
                            }
                        } else {
                            in_multiline_comment = Some((*start, *end));
                            is_comment = true;
                            break;
                        }
                    }
                }
            }
        }

        if is_comment {
            stats.comment += 1;
        } else {
            stats.code += 1;
        }
    }

    Ok(stats)
}
