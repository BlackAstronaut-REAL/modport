pub mod java;
pub mod legacy_model;
pub mod model;

// Grouped source namespaces are compatibility facades; existing paths stay public.
pub mod forge;
pub mod modern;
pub mod models;
pub mod version;

pub use java::{
    eval_int, eval_number, extract_balanced, find_numeric_constants,
    split_top_level, strip_java_comments, unquote_java_string, JavaParseError,
};
pub use legacy_model::parse_legacy_java_model;
pub use model::{parse_java_model, parse_modern_java_model};
