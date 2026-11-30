//! `Instant` that works on every target: the standard one on native
//! targets, and `web-time`'s, built on `performance.now()`, in the browser,
//! where the standard one panics.

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use std::time::Instant;
#[cfg(target_arch = "wasm32")]
pub(crate) use web_time::Instant;
