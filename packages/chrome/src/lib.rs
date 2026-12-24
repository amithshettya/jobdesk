#![forbid(unsafe_code)]
mod dom;
mod error;

pub use dom::{dump_dom_url, dump_dom_url_after};
pub use error::BrowserError;
