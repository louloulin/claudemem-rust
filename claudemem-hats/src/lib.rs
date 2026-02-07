//! ClaudeMem Hat System
//!
//! Implements the Ralph-style "hat" system for role-based orchestration.

pub mod claudemem;
pub mod hat;
pub mod registry;
pub mod router;

pub use claudemem::create_claudemem_hats;
pub use hat::{EnhancedHat, Hat, HatId, HatInput, HatOutput, Topic};
pub use registry::{HatInfo, HatRegistry};
pub use router::HatRouter;
