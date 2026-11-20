//! Component content hosted by the shared native dialog preparation owner.
use crate::*;
impl Renderer {
    pub(crate) fn prepare_component_form(
        &mut self,
        state: &ReviewWorkspaceState,
        view: crate::DialogView,
    ) -> anyhow::Result<PreparedScene> {
        let _host = self.resource_host.enter();
        crate::text_metrics::measurement_owner::with_owner(&mut self.measurement_fonts, || {
            let scale = view.scale.max(0.01);
            let layout = PreparedScene::native_dialog_layout(view.width, view.height, scale);
            let logical = layout.clone().scale_by(1. / scale);
            let (mut quads, mut text, mut hits) = (vec![], vec![], vec![]);
            crate::side_panels::library_surface::render_component_picker(
                state, &logical, &mut quads, &mut text, &mut hits,
            );
            crate::global_preferences_dialog::dialog_coordinates::scale_output(
                &mut quads,
                &mut text,
                &mut hits,
                (0, 0, 0),
                scale,
            );
            Ok(PreparedScene::from_dialog_parts(
                layout,
                quads,
                text,
                hits,
                scale,
                (view.width, view.height),
            ))
        })
    }
}
