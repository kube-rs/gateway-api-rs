#![cfg_attr(docsrs, feature(doc_cfg))]
#![deny(unsafe_code)]
#![warn(clippy::all, clippy::pedantic, missing_docs, rust_2018_idioms, unreachable_pub)]
#![allow(
    clippy::missing_errors_doc,
    clippy::module_name_repetitions,
    clippy::must_use_candidate,
    // generated API types trigger these
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
)]

//! Rust bindings for Kubernetes Gateway API [v1.7.0][gwv].
//!
//! [gwv]: https://github.com/kubernetes-sigs/gateway-api/releases/tag/v1.7.0
//!
//! # Features
//!
//! - `experimental`: enables the [experimental channel] APIs under
//!   `gateway_api::experimental`. These APIs may change or be removed without
//!   notice.
//!
//! [experimental channel]: https://gateway-api.sigs.k8s.io/docs/concepts/versioning/#release-channels

pub mod duration;
pub use duration::Duration;
/// Auto-generated Gateway API type bindings.
#[allow(missing_docs, unreachable_pub, clippy::all, clippy::pedantic, rust_2018_idioms)]
pub mod apis;
#[cfg(feature = "experimental")]
#[cfg_attr(docsrs, doc(cfg(feature = "experimental")))]
pub use apis::experimental;
pub use apis::standard::*;
