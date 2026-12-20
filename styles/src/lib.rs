//! Select styles at build time without a JavaScript toolchain.
#[rustfmt::skip]
mod generated;
pub use generated::*;

pub const LICENSE: &str = include_str!("../../LICENSE-MANTINE");

/// Return the upstream core stylesheet restricted to the requested components,
/// including shared dependencies and the three global style sheets.
pub fn bundle(components: &[Component]) -> String {
    let mask = components
        .iter()
        .fold(generated::GLOBALS, |m, c| m | c.mask());
    generated::BOUNDARIES
        .windows(2)
        .enumerate()
        .filter(|(i, _)| mask & (1 << i) != 0)
        .map(|(_, r)| &CORE[r[0]..r[1]])
        .collect()
}
