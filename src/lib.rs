pub mod request;
pub mod response;
pub mod shared;
pub mod custom_errors;

pub mod prelude {
    pub use super::request::*;
    pub use super::response::*;
    pub use super::shared::*;
    pub use super::custom_errors::*;
    pub use reqwest::Client;
}
