pub mod convert;
pub mod crop;
pub mod icon_gen;
pub mod jpeg;
pub mod png_opt;
pub mod process;
pub mod resize;
pub mod scale;
pub mod scan;
pub mod types;

pub use icon_gen::generate_icons;
pub use process::{ProgressEvent, process_batch};
pub use scan::scan_dir_images;
pub use types::{
    BatchRequest, CompressMode, ConvertFormat, FileProcessResult, IconGenRequest, IconGenResult,
    IconGenTarget, ScaleMode, cancel_set,
};
