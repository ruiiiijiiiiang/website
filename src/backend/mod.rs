mod blog;
mod fastfetch;
mod resume;

pub use blog::{get_blog_data, get_blog_posts};
pub use fastfetch::get_fastfetch_data;
#[cfg(feature = "server")]
pub use resume::resume_download;
pub use resume::{RESUME_URL, resume_available};
