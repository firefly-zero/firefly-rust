#![doc = include_str!("../README.md")]
#![cfg_attr(not(feature = "std"), no_std)]
#![deny(
    clippy::pedantic,
    clippy::alloc_instead_of_core,
    clippy::allow_attributes,
    clippy::std_instead_of_alloc,
    clippy::std_instead_of_core,
    clippy::expect_used,
    clippy::unwrap_used,
    // missing_docs
)]
#![allow(clippy::wildcard_imports)]
#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::iter_without_into_iter,
    clippy::struct_excessive_bools
)]

pub mod audio;
mod fs;
pub mod graphics;
mod input;
pub mod math;
mod menu;
mod misc;
mod net;
pub mod shapes;
mod stats;
#[cfg(feature = "firefly-toml")]
pub mod toml;

pub use fs::*;
pub use graphics::*;
pub use input::*;
pub use menu::*;
pub use misc::*;
pub use net::*;
pub use stats::*;

#[cfg(feature = "alloc")]
extern crate alloc;

#[cfg(all(target_family = "wasm", feature = "talc"))]
#[global_allocator]
static ALLOCATOR: talc::wasm::WasmDynamicTalc = talc::wasm::new_wasm_dynamic_allocator();

#[cfg(all(not(test), not(feature = "std"), target_family = "wasm"))]
#[panic_handler]
#[expect(unused_variables)]
fn handle_panic(info: &core::panic::PanicInfo) -> ! {
    #[cfg(all(feature = "alloc", feature = "panic-info"))]
    {
        let msg = alloc::format!("{info}");
        log_error(&msg);
    }
    core::arch::wasm32::unreachable()
}
