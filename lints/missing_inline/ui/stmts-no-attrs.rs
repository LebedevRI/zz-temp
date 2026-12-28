// run-rustfix
#![allow(dead_code, unused_variables)]

// ============================================================================
// Closures & Async blocks
// ============================================================================

#[inline]
fn test_expressions() {
    let closure_ok = || 42;

    let async_block_ok = async { 42 };
}

fn main() {}
