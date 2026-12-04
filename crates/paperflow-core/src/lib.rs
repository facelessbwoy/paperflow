//! Reusable PDF-to-document conversion engine.
//!
//! This crate stays independent of HTTP and frontend concerns. The document
//! model and PDF backend will be introduced in subsequent milestones.

/// Version of the PaperFlow core crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
