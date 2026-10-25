//! Image pipeline and storage. Uploaded images are never served as uploaded:
//! they are decoded, auto-oriented, stripped of metadata (EXIF/GPS) by
//! re-encoding, and resized into AVIF + WebP variants.

pub mod process;
pub mod store;

pub use process::{ProcessError, Processed, Variant, process};
pub use store::{LocalDiskStore, MediaStore, StoreError};
