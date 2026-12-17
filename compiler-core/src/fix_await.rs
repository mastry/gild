// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 The Gild contributors

//! Rewrites prefix `await e` to postfix `e.await`. A one-off converter for
//! existing Gild code, removed once prefix `await` is.

use crate::{
    ast::UntypedExpr,
    ast_folder::{
        PatternFolder, TypeAstFolder, UntypedConstantFolder, UntypedExprFolder,
        UntypedModuleFolder,
    },
    parse::error::ParseError,
    warning::WarningEmitter,
};
use src_span::SrcSpan;

/// Rewrites every prefix `await e` in a module to `e.await`. The operand of
/// a prefix `await` stops before the first `?`, so `await f()?` becomes
/// `f().await?`.
pub fn prefix_awaits_to_postfix(src: &str) -> Result<String, ParseError> {
    let parsed = crate::parse::parse_module("fix_await".into(), src, &WarningEmitter::null())?;
    let mut collector = Collector { edits: vec![] };
    let _ = collector.fold_module(parsed.module);

    let mut edits = collector.edits;
    edits.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out = src.to_string();
    for (start, end, replacement) in edits {
        out.replace_range(start as usize..end as usize, replacement);
    }
    Ok(out)
}

/// Text edits as `(start, end, replacement)`.
struct Collector {
    edits: Vec<(u32, u32, &'static str)>,
}

impl TypeAstFolder for Collector {}
impl UntypedConstantFolder for Collector {}
impl PatternFolder for Collector {}
impl UntypedModuleFolder for Collector {}

impl UntypedExprFolder for Collector {
    fn fold_await(&mut self, location: SrcSpan, value: Box<UntypedExpr>) -> UntypedExpr {
        let value_location = value.location();
        self.edits.push((location.start, value_location.start, ""));
        self.edits.push((value_location.end, value_location.end, ".await"));
        UntypedExpr::Await { location, value }
    }
}

#[cfg(test)]
mod tests {
    use super::prefix_awaits_to_postfix;

    fn convert(body: &str) -> String {
        let src = format!("async fn main() {{\n  {body}\n}}\n");
        let out = prefix_awaits_to_postfix(&src).expect("parses");
        let out = out
            .strip_prefix("async fn main() {\n  ")
            .and_then(|out| out.strip_suffix("\n}\n"))
            .expect("same wrapper")
            .to_string();
        let again = format!("async fn main() {{\n  {out}\n}}\n");
        assert_eq!(
            prefix_awaits_to_postfix(&again).expect("output parses"),
            again,
            "output still has a prefix await"
        );
        out
    }

    #[test]
    fn call() {
        assert_eq!(convert("await f()"), "f().await");
    }

    #[test]
    fn stops_before_try() {
        assert_eq!(convert("await f()?.name"), "f().await?.name");
    }

    #[test]
    fn whole_call_chain() {
        assert_eq!(convert("await a.b(c).d"), "a.b(c).d.await");
    }

    #[test]
    fn nested() {
        assert_eq!(convert("await await p"), "p.await.await");
    }

    #[test]
    fn in_arguments() {
        assert_eq!(convert("f(await g(), await h())"), "f(g().await, h().await)");
    }

    #[test]
    fn block() {
        assert_eq!(convert("await { p }"), "{ p }.await");
    }

    #[test]
    fn case() {
        assert_eq!(
            convert("await case x { _ -> p }"),
            "case x { _ -> p }.await"
        );
    }

    #[test]
    fn promise_await_function_unchanged() {
        assert_eq!(convert("promise.await(p, f)"), "promise.await(p, f)");
        assert_eq!(
            convert("use x <- promise.await(p)\n  x"),
            "use x <- promise.await(p)\n  x"
        );
    }
}
