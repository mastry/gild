// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gleam contributors

//! Markdown sent to the editor.

use std::borrow::Cow;

/// Relabels fenced code blocks marked `gleam` as `gild`.
///
/// Editors choose a highlighter from a fence's language name. Doc comments
/// written before the fork (and in Hex packages) label their examples
/// `gleam`, which would get no highlighting, or Gleam's grammar.
pub fn gild_code_fences(markdown: &str) -> Cow<'_, str> {
    if !markdown.contains("gleam") {
        return Cow::Borrowed(markdown);
    }
    let mut out = String::with_capacity(markdown.len());
    let mut fence: Option<(char, usize)> = None;

    for line in markdown.split_inclusive('\n') {
        let trimmed = line.trim_start();
        let indent = line.len() - trimmed.len();
        let fence_char = trimmed.chars().next().filter(|c| *c == '`' || *c == '~');
        let fence_len = fence_char.map_or(0, |c| trimmed.chars().take_while(|x| *x == c).count());

        match (fence, fence_char) {
            // Opening fence: relabel a `gleam` info string.
            (None, Some(c)) if indent <= 3 && fence_len >= 3 => {
                fence = Some((c, fence_len));
                let rest = &trimmed[fence_len..];
                let info = rest.trim_start();
                let info_start = indent + fence_len + (rest.len() - info.len());
                let is_gleam = info.strip_prefix("gleam").is_some_and(|after| {
                    after
                        .chars()
                        .next()
                        .is_none_or(|c| !c.is_alphanumeric() && c != '_')
                });
                if is_gleam {
                    out.push_str(&line[..info_start]);
                    out.push_str("gild");
                    out.push_str(&line[info_start + "gleam".len()..]);
                    continue;
                }
            }
            // Closing fence: same character, at least as long, nothing after.
            (Some((open_char, open_len)), Some(c))
                if c == open_char
                    && fence_len >= open_len
                    && trimmed[fence_len..].trim().is_empty() =>
            {
                fence = None;
            }
            _ => {}
        }
        out.push_str(line);
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::gild_code_fences;

    #[test]
    fn relabels_gleam_fences() {
        assert_eq!(
            gild_code_fences("Example:\n```gleam\nlet x = 1\n```\n"),
            "Example:\n```gild\nlet x = 1\n```\n"
        );
        assert_eq!(
            gild_code_fences("~~~~ gleam\nx\n~~~~"),
            "~~~~ gild\nx\n~~~~"
        );
        assert_eq!(
            gild_code_fences("  ```gleam {.x}\nx\n  ```"),
            "  ```gild {.x}\nx\n  ```"
        );
    }

    #[test]
    fn leaves_other_text_alone() {
        for text in [
            "Uses gleam/list.",
            "```gleamy\nx\n```",
            "```js\nconst gleam = 1\n```",
            "```\n```gleam\n```",
            "    ```gleam\n",
        ] {
            assert_eq!(gild_code_fences(text), text, "{text:?}");
        }
    }

    #[test]
    fn relabels_every_block() {
        assert_eq!(
            gild_code_fences("```gleam\na\n```\ntext\n```gleam\nb\n```"),
            "```gild\na\n```\ntext\n```gild\nb\n```"
        );
    }
}
