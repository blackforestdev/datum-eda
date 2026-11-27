//! Resolve the exact local selection and expand its marks in one undoable journal batch.
use super::{NativeWriteContext, PreparedLibraryChange, WriteProvenance, refusal};
use crate::{
    api::native_write::BatchComposer,
    board::graphics::GraphicGeometry,
    error::EngineError,
    ir::geometry::Point,
    library_assets::{AssetKind, AssetRevisionRef},
    pool::library_artwork::{ArtworkOrigin, LibraryArtwork, Mark, PlacementContext, TargetSurface},
    substrate::{
        Operation, SourceShardKind,
        library_asset_resolver::{LibraryAssetLimits, read_state, resolve_state},
    },
};
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
#[serde(tag = "context", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Destination {
    Board { layer: i32 },
    Sheet { sheet: Uuid },
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    asset: AssetRevisionRef,
    placement: Uuid,
    at: Point,
    destination: Destination,
    #[serde(default)]
    parameters: BTreeMap<String, String>,
}

impl Request {
    pub(super) fn prepare(
        self,
        c: &NativeWriteContext<'_>,
        provenance: WriteProvenance,
        limits: LibraryAssetLimits,
    ) -> Result<PreparedLibraryChange, EngineError> {
        let state = read_state(c.project_root, limits)?;
        let snapshot = resolve_state(c.project_root, &state, &BTreeMap::new(), limits)?;
        if !snapshot.lock().assets.iter().any(|l| l.asset == self.asset) {
            return Err(refusal(
                "Artwork must name an installed, selected exact revision",
            ));
        }
        let asset = snapshot
            .assets()
            .get(&self.asset)
            .ok_or_else(|| refusal("Selected artwork is missing"))?;
        let context = match asset.revision().kind {
            AssetKind::Graphic => PlacementContext::Board,
            AssetKind::SheetFrame => PlacementContext::Sheet,
            _ => return Err(refusal("Placement requires a Graphic or SheetFrame")),
        };
        let raw = asset.payload().value();
        LibraryArtwork::validate(raw, context)?;
        let art: LibraryArtwork = serde_json::from_value(raw.clone())?;
        let mut parameters = art.parameters.clone();
        for (k, v) in &self.parameters {
            let field = parameters
                .get_mut(k)
                .ok_or_else(|| refusal("Unknown artwork parameter"))?;
            *field = v.clone();
        }
        if self.placement.is_nil() {
            return Err(refusal("Artwork requires a placement identity"));
        }
        let mut batch = BatchComposer::compose(c.model, provenance);
        let mut ids = Vec::new();
        match self.destination {
            Destination::Board { layer } => {
                if context != PlacementContext::Board {
                    return Err(refusal("A sheet frame cannot be placed on a board"));
                }
                let board = c
                    .model
                    .materialized_source_shard_value(SourceShardKind::BoardRoot)?;
                let bid: Uuid = serde_json::from_value(board["uuid"].clone())?;
                let stack: crate::board::Stackup =
                    serde_json::from_value(board["stackup"].clone())?;
                let mut rows = stack.layers.iter().filter(|l| l.id == layer);
                let face = rows
                    .next()
                    .ok_or_else(|| refusal("Artwork layer is absent"))?;
                if rows.next().is_some() {
                    return Err(refusal("Artwork layer is ambiguous"));
                }
                if !art.target_surface.accepts(&face.layer_type) {
                    return Err(refusal(
                        "Selected board layer has the wrong function for this Graphic",
                    ));
                }
                let mut map_present = board.get("graphics").is_some();
                for mark in &art.geometry {
                    let source = self.origin(mark.uuid(), art.target_surface);
                    let (geometry, width) = match mark {
                        Mark::Text {
                            text,
                            position,
                            height_nm,
                            ..
                        } => {
                            let text: crate::board::BoardText = serde_json::from_value(json!({
                                "uuid":source.object_id(),"position":self.position(*position)?,
                                "text":render(text,&parameters)?,"rotation":0,"layer":layer,"height_nm":height_nm,
                                "family":crate::text::FAMILY_NEWSTROKE,"family_source":"explicit"
                            }))?;
                            let strokes = crate::text::layout_text_strokes_from_board_text(&text)
                                .map_err(|err| {
                                refusal(format!("Cannot shape graphic text: {err:?}"))
                            })?;
                            let width = strokes
                                .first()
                                .ok_or_else(|| {
                                    refusal("Placed graphic text has no visible strokes")
                                })?
                                .width_nm;
                            if strokes.iter().any(|stroke| stroke.width_nm != width) {
                                return Err(refusal("Graphic text strokes require a uniform pen"));
                            }
                            let segments = strokes.into_iter().map(|s| [s.from, s.to]).collect();
                            (GraphicGeometry::Strokes { segments }, width)
                        }
                        _ => self.graphic(mark)?,
                    };
                    let id = source.object_id();
                    if c.model.objects.contains_key(&id) {
                        return Err(refusal("Artwork mark already exists"));
                    }
                    let graphic = json!({"uuid":id,"layer":layer,"geometry":geometry,"width":width,"artwork_origin":source});
                    batch = batch.push_op(Operation::CreateBoardGraphic {
                        board_id: bid,
                        graphic_id: id,
                        graphic,
                        map_was_present: map_present,
                    });
                    map_present = true;
                    ids.push(id);
                }
            }
            Destination::Sheet { sheet } => {
                if context != PlacementContext::Sheet {
                    return Err(refusal("A board Graphic cannot be placed on a sheet"));
                }
                for mark in &art.geometry {
                    let id = Uuid::new_v5(&self.placement, mark.uuid().as_bytes());
                    let origin = self.origin(mark.uuid(), art.target_surface);
                    if let Mark::Text {
                        text,
                        position,
                        height_nm,
                        ..
                    } = mark
                    {
                        if c.model.objects.contains_key(&id) {
                            return Err(refusal("Frame text already exists"));
                        }
                        let text = json!({
                            "uuid": id, "text": render(text, &parameters)?,
                            "position": self.position(*position)?, "rotation": 0,
                            "height_nm": height_nm, "artwork_origin": origin,
                        });
                        batch = batch.push_op(Operation::CreateSchematicText {
                            sheet_id: sheet,
                            text_id: id,
                            text,
                        });
                        ids.push(id);
                        continue;
                    }
                    for (id, drawing) in self.sheet_drawings(mark, id)? {
                        let mut drawing = serde_json::to_value(drawing)?;
                        let fields = drawing
                            .as_object_mut()
                            .and_then(|o| o.values_mut().next())
                            .ok_or_else(|| refusal("Frame drawing has no shape"))?;
                        fields["artwork_origin"] = serde_json::to_value(&origin)?;
                        if c.model.objects.contains_key(&id) {
                            return Err(refusal("Frame geometry already exists"));
                        }
                        batch = batch.push_op(Operation::CreateSchematicDrawing {
                            sheet_id: sheet,
                            drawing_id: id,
                            drawing,
                        });
                        ids.push(id);
                    }
                }
            }
        }
        let prepared = batch.finish()?;
        Ok(PreparedLibraryChange {
            prepared,
            summary: json!({"action":"place_artwork","placement":self.placement,"asset":self.asset,"marks":ids,"placement_context":context,"target_surface":art.target_surface,"rights":art.rights}),
        })
    }
    fn position(&self, p: Point) -> Result<Point, EngineError> {
        let add = |a: i64, b: i64| {
            a.checked_add(b)
                .ok_or_else(|| refusal("Artwork placement coordinate overflow"))
        };
        Ok(Point::new(add(p.x, self.at.x)?, add(p.y, self.at.y)?))
    }
    fn origin(&self, mark: Uuid, target_surface: TargetSurface) -> ArtworkOrigin {
        ArtworkOrigin {
            asset: self.asset.clone(),
            placement: self.placement,
            mark,
            target_surface,
            at: self.at,
            parameters: self.parameters.clone(),
        }
    }

    fn sheet_drawings(
        &self,
        mark: &Mark,
        id: Uuid,
    ) -> Result<Vec<(Uuid, crate::schematic::SchematicPrimitive)>, EngineError> {
        use crate::schematic::SchematicPrimitive as Drawing;
        let line = |uuid, from, to, width_nm| {
            Ok((
                uuid,
                Drawing::Line {
                    uuid,
                    from: self.position(from)?,
                    to: self.position(to)?,
                    width_nm: Some(width_nm),
                },
            ))
        };
        match mark {
            Mark::Polyline {
                points, width_nm, ..
            } => points
                .windows(2)
                .enumerate()
                .map(|(n, pair)| {
                    line(
                        Uuid::new_v5(&id, n.to_string().as_bytes()),
                        pair[0],
                        pair[1],
                        *width_nm,
                    )
                })
                .collect(),
            Mark::Line {
                from, to, width_nm, ..
            } => Ok(vec![line(id, *from, *to, *width_nm)?]),
            Mark::Rectangle {
                min,
                max,
                width_nm,
                filled,
                ..
            } => Ok(vec![(
                id,
                Drawing::Rect {
                    uuid: id,
                    min: self.position(*min)?,
                    max: self.position(*max)?,
                    width_nm: Some(*width_nm),
                    filled: Some(*filled),
                },
            )]),
            Mark::Circle {
                center,
                radius_nm,
                width_nm,
                filled,
                ..
            } => Ok(vec![(
                id,
                Drawing::Circle {
                    uuid: id,
                    center: self.position(*center)?,
                    radius: *radius_nm,
                    width_nm: Some(*width_nm),
                    filled: Some(*filled),
                },
            )]),
            Mark::Text { .. } => Err(refusal("Frame text requires a schematic text object")),
        }
    }
    fn graphic(&self, mark: &Mark) -> Result<(GraphicGeometry, i64), EngineError> {
        Ok(match mark {
            Mark::Line {
                from, to, width_nm, ..
            } => (
                GraphicGeometry::Line {
                    from: self.position(*from)?,
                    to: self.position(*to)?,
                },
                *width_nm,
            ),
            Mark::Rectangle {
                min,
                max,
                filled,
                width_nm,
                ..
            } => (
                GraphicGeometry::Rectangle {
                    from: self.position(*min)?,
                    to: self.position(*max)?,
                    filled: *filled,
                },
                *width_nm,
            ),
            Mark::Circle {
                center,
                radius_nm,
                filled,
                width_nm,
                ..
            } => (
                GraphicGeometry::Circle {
                    center: self.position(*center)?,
                    radius: *radius_nm,
                    filled: *filled,
                },
                *width_nm,
            ),
            Mark::Polyline {
                points, width_nm, ..
            } => {
                let path: Vec<_> = points
                    .iter()
                    .map(|p| self.position(*p))
                    .collect::<Result<_, _>>()?;
                let geometry = if path.first() == path.last() {
                    GraphicGeometry::Strokes {
                        segments: path.windows(2).map(|p| [p[0], p[1]]).collect(),
                    }
                } else {
                    GraphicGeometry::Polyline { points: path }
                };
                (geometry, *width_nm)
            }
            Mark::Text { .. } => return Err(refusal("Artwork text needs a text object")),
        })
    }
}
fn render(text: &str, parameters: &BTreeMap<String, String>) -> Result<String, EngineError> {
    let mut s = text;
    let mut result = String::new();
    while let Some((prefix, remaining)) = s.split_once("${") {
        let (name, rest) = remaining
            .split_once('}')
            .ok_or_else(|| refusal("Unterminated artwork parameter"))?;
        result.push_str(prefix);
        result.push_str(
            parameters
                .get(name)
                .ok_or_else(|| refusal("Undefined artwork parameter"))?,
        );
        s = rest;
    }
    result.push_str(s);
    Ok(result)
}
