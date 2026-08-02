//! Hardware-independent application logic.
//!
//! Keeping this crate unaware of GPIO, displays, and SD drivers lets us test the
//! important data-handling code on a normal computer before putting it on a device.

pub mod document;
pub mod path;

pub use document::{Document, EditorCommand};
pub use path::{DocumentName, NameError};
