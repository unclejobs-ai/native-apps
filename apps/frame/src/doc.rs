//! Pure document helpers: split Markdown into translatable blocks, put a
//! translation back together, and read the outline the left list shows.

use native_core::api::Block;

/// One Markdown block. Code fences are kept whole and never translated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub text: String,
    pub translate: bool,
}

/// Split `body` on blank lines, keeping fenced code blocks (```) whole.
pub fn parts(body: &str) -> Vec<Part> {
    let mut out = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut in_fence = false;
    let flush = |current: &mut Vec<&str>, out: &mut Vec<Part>, translate: bool| {
        if !current.is_empty() {
            out.push(Part {
                text: current.join("\n"),
                translate,
            });
            current.clear();
        }
    };
    for line in body.lines() {
        let fence = line.trim_start().starts_with("```");
        if in_fence {
            current.push(line);
            if fence {
                in_fence = false;
                flush(&mut current, &mut out, false);
            }
        } else if fence {
            flush(&mut current, &mut out, true);
            in_fence = true;
            current.push(line);
        } else if line.trim().is_empty() {
            flush(&mut current, &mut out, true);
        } else {
            current.push(line);
        }
    }
    flush(&mut current, &mut out, !in_fence);
    out
}

/// The blocks to send to `/api/media/translate`: translatable parts, id = part index.
pub fn blocks(parts: &[Part]) -> Vec<Block> {
    parts
        .iter()
        .enumerate()
        .filter(|(_, p)| p.translate)
        .map(|(i, p)| Block {
            id: i.to_string(),
            text: p.text.clone(),
        })
        .collect()
}

/// Put translated blocks back in place; a part with no result keeps its original text.
pub fn merge(parts: &[Part], results: &[Block]) -> String {
    parts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let id = i.to_string();
            results
                .iter()
                .find(|b| b.id == id)
                .map_or(p.text.as_str(), |b| b.text.as_str())
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// One outline row: a heading level (1–6) and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub level: u8,
    pub text: String,
}

/// Headings outside code fences.
pub fn outline(body: &str) -> Vec<Entry> {
    let mut in_fence = false;
    let mut out = Vec::new();
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let hashes = line.bytes().take_while(|b| *b == b'#').count();
        if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
            #[allow(clippy::cast_possible_truncation, reason = "1..=6")]
            out.push(Entry {
                level: hashes as u8,
                text: line[hashes..].trim().to_owned(),
            });
        }
    }
    out
}

/// Outline rows whose text contains `query` (case-insensitive); all rows for an empty query.
pub fn filter<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let q = query.trim().to_lowercase();
    entries
        .iter()
        .filter(|e| q.is_empty() || e.text.to_lowercase().contains(&q))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "# Title\n\nOne para\nstill one.\n\n```rust\nlet a = 1;\n\nlet b = 2;\n```\n\n## Next\n\nLast.";

    #[test]
    fn splits_and_keeps_fences_whole() {
        let p = parts(BODY);
        assert_eq!(p.len(), 5);
        assert_eq!(p[1].text, "One para\nstill one.");
        assert!(!p[2].translate);
        assert_eq!(p[2].text, "```rust\nlet a = 1;\n\nlet b = 2;\n```");
        assert_eq!(
            blocks(&p).iter().map(|b| b.id.as_str()).collect::<Vec<_>>(),
            ["0", "1", "3", "4"]
        );
    }

    #[test]
    fn merge_puts_translations_back_and_keeps_code() {
        let p = parts(BODY);
        let results = [
            Block {
                id: "0".into(),
                text: "# 제목".into(),
            },
            Block {
                id: "4".into(),
                text: "끝.".into(),
            },
        ];
        let merged = merge(&p, &results);
        assert!(merged.starts_with("# 제목\n\nOne para"));
        assert!(merged.contains("let b = 2;\n```"));
        assert!(merged.ends_with("끝."));
    }

    #[test]
    fn outline_skips_code_and_filters() {
        let o = outline("# A\n```\n# not\n```\n## Bee\n#nospace");
        assert_eq!(
            o,
            [
                Entry {
                    level: 1,
                    text: "A".into()
                },
                Entry {
                    level: 2,
                    text: "Bee".into()
                }
            ]
        );
        assert_eq!(filter(&o, "bE").len(), 1);
        assert_eq!(filter(&o, " ").len(), 2);
    }
}
