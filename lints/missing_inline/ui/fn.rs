// run-rustfix
#![allow(dead_code, unused_variables)]

// ============================================================================
// Free functions
// ============================================================================

fn free_fn_missing() {}

async fn free_async_fn_missing() {}

#[inline]
fn free_fn_ok() {}

#[inline(always)]
fn free_fn_always_ok() {}

#[inline(never)]
fn free_fn_never_ok() {}

// ============================================================================
// Associated functions in an inherent `impl`
// ============================================================================

struct Helper;

impl Helper {
    fn inherent_assoc_fn_missing() {}

    fn inherent_method_missing(&self) {}

    async fn inherent_async_method_missing(&self) {}

    #[inline]
    fn inherent_method_ok(&self) {}
}

// ========================================================================
// Associated functions in a trait definition with a default body
// ========================================================================

trait MyTrait {
    fn trait_required_fn();

    fn trait_default_fn_missing() {}

    #[inline]
    fn trait_default_fn_ok() {}
}

// ============================================================================
// Associated functions in a trait `impl`
// ============================================================================

impl MyTrait for Helper {
    fn trait_default_fn_missing() {}

    #[inline]
    fn trait_required_fn() {}
}

fn main() {}
