//! What this package says it can do: the declaration of the format (data the catalog carries unchanged).
//!
//! Pattern: Value Object – built once; the facts are named here and nowhere else.

use fs_kernel_formats::{Ending, FormatSpec, KindKey, MediaType, Openness};
use fs_kernel_interfaces::object::CheckedName as _;

/// The shape a reading fills and a writing starts from. NOT `document`: both this package and the plain Markdown package claim
/// `.md`, the shape keeps the resolver from offering a task list when a document is opened and the other way round.
pub const SHAPE: &str = "task-list";
/// The media type of a Markdown file.
pub const TEXT_MEDIA_TYPE: &str = "text/markdown";

/// The declaration of the package. The package runs unsealed in the process of whoever calls it (it opens no file, no network and
/// keeps no store, but the declaration has no field for "sealed" yet): the host that runs it says where it runs.
///
/// # Panics
/// Never: the media type, the ending and the kind are valid words.
#[must_use]
pub fn spec() -> FormatSpec {
    let mut spec = FormatSpec::new(MediaType::new(TEXT_MEDIA_TYPE).expect("a media type"));
    spec.endings.push(Ending::new("md").expect("an ending"));
    spec.reads = true;
    spec.writes = true;
    spec.shapes.push(KindKey::parse(SHAPE).expect("a kind"));
    spec.standard
        .push_str("CommonMark 0.31 with the GFM task list extension");
    spec.open = Openness::Specification;
    spec.open_reason
        .push_str("a free, complete specification (CommonMark, GitHub Flavored Markdown)");
    spec.loses.push(
        "everything of the file that is not a task item stays in the file and is not read"
            .to_owned(),
    );
    spec
}
