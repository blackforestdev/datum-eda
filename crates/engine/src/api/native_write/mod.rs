//! The single engine-owned authoring surface for native design mutations.
//!
//! Every native write — CLI, daemon, GUI, MCP — is authored here: builders in
//! the per-domain family modules compose typed [`crate::substrate::Operation`]s
//! into a guarded, revision-stamped [`PreparedWrite`]; callers are thin
//! argument-parsers over this facade and never hand-roll batches. Builders
//! are build-only (they return a [`PreparedWrite`] and never touch disk);
//! committing is the separate [`commit_prepared`] step through the one
//! journaled `commit()` path, so proposal and dry-run flows share the exact
//! same builders as direct commits.
//!
//! Module map:
//! - [`context`] — provenance, batch building, build/commit split (the
//!   contract every family builds on)
//! - [`guards`] — object-revision guard insertion
//! - [`ids`] — deterministic v5 object-id derivation conventions
//! - the remaining family modules are the declared migration targets for the
//!   CLI's hand-rolled operation authoring; they are populated family by
//!   family and this module list is final (later migrations edit only their
//!   own family file).

pub mod alignment_geometry;
pub mod artifacts;
pub mod board_annotations;
pub mod board_components;
pub mod board_layout;
pub mod board_routing;
pub mod component_instances;
pub mod context;
pub mod design_clipboard;
pub mod design_clipboard_edit;
mod design_clipboard_receipt;
#[cfg(test)]
mod design_clipboard_receipt_tests;
pub mod design_clipboard_symbols;
#[cfg(test)]
mod design_clipboard_tests;
pub mod durability;
pub mod electrical;
pub mod forward_annotation;
pub mod genesis;
pub mod guards;
pub mod history;
pub mod ids;
pub mod imports;
pub mod library;
pub mod library_acquisition;
#[cfg(test)]
mod library_acquisition_tests;
pub(crate) mod library_asset_adoption;
pub mod library_assets;
pub mod library_definition;
pub mod library_footprint;
pub mod library_gui;
pub mod library_pin_pad_map;
pub mod library_store;
pub mod manufacturing;
pub mod output_jobs;
pub mod process;
pub mod project;
pub mod registry;
pub mod revision;
pub mod schematic_alignment;
pub mod schematic_annotation;
pub mod schematic_assignment;
pub mod schematic_bus;
pub mod schematic_child_sheet;
pub mod schematic_connectivity;
mod schematic_custom_fields;
mod schematic_delete;
pub mod schematic_delete_proposal;
mod schematic_design_move;
mod schematic_disposition;
pub mod schematic_edit;
pub mod schematic_field_batch;
pub mod schematic_gate_placement;
pub mod schematic_interface_binding;
pub mod schematic_junction_move;
#[cfg(test)]
mod schematic_junction_move_tests;
mod schematic_label_edit;
pub mod schematic_label_move;
pub mod schematic_library;
mod schematic_marker;
mod schematic_port;
pub mod schematic_port_move;
pub mod schematic_project_annotation;
mod schematic_selected_source;
mod schematic_selection_edit;
pub mod schematic_sheets;
mod schematic_symbol_edit_receipt;
pub mod schematic_symbol_move;
mod schematic_symbol_payload;
pub mod schematic_symbols;
pub mod schematic_text;
pub mod schematic_wire_edit;
pub mod schematic_wire_edit_adapter;
#[cfg(test)]
mod schematic_wire_edit_adapter_tests;
#[cfg(test)]
mod schematic_wire_lifecycle_adapter_tests;
pub mod waivers;

#[cfg(test)]
mod project_units_receipt_tests;
#[cfg(test)]
mod test_support;

pub use context::{BatchComposer, PreparedWrite, WriteProvenance, build_batch, commit_prepared};

/// Initial source-qualified, connected board creation.
pub mod schematic_board_transfer;
