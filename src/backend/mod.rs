pub mod icon_gen;
pub mod jpeg;
pub mod png_opt;
pub mod process;
pub mod resize;
pub mod scan;
pub mod types;
pub mod webp;

pub use icon_gen::generate_icons;
pub use process::{process_batch, ProgressEvent};
pub use scan::scan_dir_images;
pub use types::{
    cancel_set, BatchRequest, CompressMode, FileProcessResult, IconGenRequest, IconGenResult,
    IconGenTarget,
};
