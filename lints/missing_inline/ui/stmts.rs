// run-rustfix
#![allow(dead_code, unused_variables)]
#![feature(stmt_expr_attributes)]
// ============================================================================
// Closures & Async blocks
// ============================================================================
#[inline]
fn test_expressions() {
    let closure_missing = || 42;

    let closure_ok = #[inline]
    || 42;

    let async_block_missing = async { 42 };

    let async_block_ok = #[inline]
    async {
        42
    };
}

fn main() {}
