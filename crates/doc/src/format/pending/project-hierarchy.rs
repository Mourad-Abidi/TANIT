//! Optional multi-environment project hierarchy (`project` on `Document`, holding
//! `Project`, `EnvironmentKind`, and non-CAD / multi-document project state). Older designs
//! without `project` open as a single-document CAD project (or CAD + DATA if `spreadsheet`
//! is present). The last release opens a design with `project` with a newer-format warning
//! and preserves the field on save.
