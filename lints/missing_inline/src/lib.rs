#![feature(default_field_values)]
#![feature(rustc_private)]
#![warn(unused_extern_crates)]

extern crate rustc_attr_ir;
extern crate rustc_hir;
extern crate rustc_span;

use clippy_utils::{diagnostics::span_lint_and_sugg, source::snippet_indent};
use rustc_attr_ir::find_attr;
use rustc_hir::{Body, FnDecl, intravisit::FnKind};
use rustc_lint::{Applicability, LateContext, LateLintPass};
use rustc_span::{Span, def_id::LocalDefId, sym};

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Detects all 6 valid syntactic placements of `#[inline]` and reports their status.
    pub MISSING_INLINE,
    Warn,
    "inspects all valid `#[inline]` placements"
}

impl<'tcx> LateLintPass<'tcx> for MissingInline {
    fn check_fn(
        &mut self,
        cx: &LateContext<'tcx>,
        kind: FnKind<'tcx>,
        _decl: &'tcx FnDecl<'tcx>,
        _body: &'tcx Body<'tcx>,
        span: Span,
        def_id: LocalDefId,
    ) {
        const ATTR: &str = "#[inline]";
        if let hir_id = cx.tcx.local_def_id_to_hir_id(def_id)
            && find_attr!(cx.tcx.hir_attrs(hir_id), Inline(..))
        {
            return;
        }

        if clippy_utils::is_test_function(cx.tcx, def_id) {
            return;
        }
        if let FnKind::ItemFn(ident, ..) = kind
            && ident.name == sym::main
        {
            return;
        };

        if matches!(kind, FnKind::Closure) {
            // FIXME: `#![feature(stmt_expr_attributes)]`
            return;
        }

        let indent = snippet_indent(cx, span).unwrap_or_default();
        span_lint_and_sugg(
            cx,
            MISSING_INLINE,
            span.shrink_to_lo(),
            format!("missing `{ATTR}` attribute on function"),
            format!("add `{ATTR}`"),
            format!("{ATTR}\n{indent}"),
            Applicability::MachineApplicable,
        );
    }
}

#[test]
fn ui() {
    dylint_testing::ui::Test::src_base(env!("CARGO_PKG_NAME"), "ui")
        .rustc_flags(["--edition", "2024"])
        .run();
}
