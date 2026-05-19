//! Business logic — agnostic of transport. Functions take repositories and
//! domain values; HTTP/gRPC handlers translate.

pub mod alert;
pub mod command;
pub mod device;
pub mod enrollment;
