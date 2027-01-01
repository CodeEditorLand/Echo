//! # Echo::Boundary::Summary: the product-plane boundary report shape
//!
//! ## Contract
//!
//! - `BoundarySummaryType`: `Common::Boundary::Summary`, the report shape
//!   `Report::Fn` returns.
//!
//! ## Limits
//!
//! - Type alias only; the shape is owned by `Common::Boundary::Summary`.

/// Product-plane boundary report.
pub type BoundarySummaryType = Common::Boundary::Summary;
