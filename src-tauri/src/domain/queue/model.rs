//! Queue types. The engine in `kiri_ytb_core` defines them; the domain re-exports them.

pub use kiri_ytb_core::{
    model::{Job, NewJob},
    queue::QueueState,
};
