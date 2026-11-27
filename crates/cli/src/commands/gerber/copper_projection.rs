use super::*;
use crate::NativeProjectProductionProjectionView;

pub(super) struct NativeGerberCopperProjection {
    pub(super) project_root: String,
    pub(super) board_path: String,
    pub(super) layer: i32,
    pub(super) gerber: String,
    pub(super) context: NativeCopperLayerContext,
    pub(super) production_projection: NativeProjectProductionProjectionView,
}

fn production_projection_view(
    projection_kind: &str,
    projection_contract: &str,
    model_revision: String,
    bytes: &[u8],
) -> NativeProjectProductionProjectionView {
    NativeProjectProductionProjectionView {
        projection_kind: projection_kind.to_string(),
        projection_contract: projection_contract.to_string(),
        model_revision,
        byte_count: bytes.len(),
        sha256: compute_source_hash_bytes(bytes),
    }
}

pub(super) fn render_native_project_gerber_copper_projection(
    root: &Path,
    layer: i32,
) -> Result<NativeGerberCopperProjection> {
    let (project, model) = crate::commands::gerber::artwork::load_output_board_and_model(root)?;
    let context = resolve_native_project_copper_layer_context(&project, Some(&model), layer)?;
    let gerber = render_copper_context(layer, &context)?;
    let production_projection = production_projection_view(
        "gerber_copper_layer",
        "datum.production_projection.gerber_copper_layer.v1",
        model.model_revision.0,
        gerber.as_bytes(),
    );
    Ok(NativeGerberCopperProjection {
        project_root: project.root.display().to_string(),
        board_path: project.board_path.display().to_string(),
        layer,
        gerber,
        context,
        production_projection,
    })
}

pub(super) fn render_copper_context(
    layer: i32,
    context: &NativeCopperLayerContext,
) -> Result<String> {
    eda_engine::export::render_source_bound_copper_layer(
        layer,
        &context.pads,
        &context.tracks,
        &context.zones,
        &context.vias,
        &context.source_bound,
    )
    .and_then(|base| {
        eda_engine::export::append_rs274x_board_graphics(&base, layer, &context.graphics)
    })
    .context("failed to render native board copper layer as RS-274X")
}
