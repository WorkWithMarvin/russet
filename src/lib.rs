//! Publish selected Laravel Rust routes and Markdown collections as static HTML.
//!
//! Register [`RussetServiceProvider`], select routes and collections in
//! [`RussetConfig`], then run the `russet:build` command. Each page is rendered through the
//! application router, so handlers, middleware and views behave as they do on a server.
#![warn(missing_docs)]
mod build;
mod config;
mod console;
mod content;
mod dev;
mod error;
mod export;
mod feed;
#[cfg(feature = "inertia")]
pub mod inertia;
mod links;
mod paths;
mod plan;
mod provider;
mod publish;
mod search;
mod site;
mod suggest;
pub use search::{Search, SearchDocument, SearchProvider};
mod taxonomy;

pub use build::{
    BrokenLink, BuildContext, BuildOptions, BuildReport, BuildService, BuildStage, BuildTask,
    BuildTimings, InlineReason, PageWriterMode, PageWriterReport,
};
pub use config::{MarkdownCollection, RussetConfig};
pub use content::{ContentEntry, ContentRepository, Heading, Metadata};
pub use error::{BuildError, RenderFailure, Result};
pub use feed::Feed;
pub use plan::{ExportSource, ExportTarget, RouteProvider};
pub use provider::{RussetServiceProvider, Seo};
pub use taxonomy::{Taxonomy, Term, TermLink};

/// Returns true while the current task is rendering pages for a static build (`russet:build` / `russet:check`).
///
/// Middleware that adds per-request dynamic headers or nonces (such as Content Security Policy)
/// can check this to emit deterministic static HTML.
pub fn is_building() -> bool {
    provider::in_build()
}
