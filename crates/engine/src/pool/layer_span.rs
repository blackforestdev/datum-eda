//! Footprint-local restrictions retain their full function span when placed.
use crate::{
    board::{ArtworkFunction, Stackup, StackupLayerType},
    error::EngineError,
    pool::process::ProcessSourceCapability,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerFunction {
    Copper,
    Mask,
    Paste,
    Adhesive,
    Silkscreen,
    Assembly,
    UserDrawings,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelativePosition {
    Top,
    Bottom,
    Inner(usize),
    Unpaired,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RelativeLayer {
    pub function: LayerFunction,
    pub relative_position: RelativePosition,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerSpan {
    Layers(BTreeSet<RelativeLayer>),
    Wildcard(LayerFunction),
    Range {
        from: RelativeLayer,
        to: RelativeLayer,
    },
}

#[derive(Default)]
pub struct ResolvedSpan {
    pub board_layers: BTreeSet<i32>,
    pub functions: BTreeSet<RelativeLayer>,
    pub component_faces: BTreeSet<i32>,
}

fn invalid(s: &str) -> EngineError {
    EngineError::Validation(s.into())
}

impl LayerSpan {
    pub fn placed(
        &self,
        stack: &Stackup,
        placement: i32,
        process: Option<&ProcessSourceCapability>,
    ) -> Result<ResolvedSpan, EngineError> {
        use LayerFunction::*;
        use RelativePosition::{Bottom, Inner, Top, Unpaired};
        let mut copper: Vec<_> = stack
            .layers
            .iter()
            .filter(|l| l.layer_type == StackupLayerType::Copper)
            .map(|l| l.id)
            .collect();
        let first = *copper
            .first()
            .ok_or_else(|| invalid("Missing exterior copper"))?;
        let last = *copper.last().unwrap();
        let back = placement != first;
        if back {
            if placement != last {
                return Err(invalid("Layer span needs an exterior placement"));
            }
            copper.reverse();
        }
        let index = |l: RelativeLayer| -> Result<usize, EngineError> {
            if l.function != Copper {
                return Err(invalid("A conductive range needs copper endpoints"));
            }
            match l.relative_position {
                Top => Ok(0),
                Bottom => Ok(copper.len() - 1),
                Inner(n) if n > 0 && n < copper.len() - 1 => Ok(n),
                _ => Err(invalid("No matching relative copper position")),
            }
        };
        let class = |function, position| RelativeLayer {
            function,
            relative_position: position,
        };
        let range = |a: usize, b: usize| {
            (a.min(b)..=a.max(b))
                .map(|n| {
                    class(
                        Copper,
                        if n == 0 {
                            Top
                        } else if n + 1 == copper.len() {
                            Bottom
                        } else {
                            Inner(n)
                        },
                    )
                })
                .collect()
        };
        let members: BTreeSet<_> = match self {
            Self::Layers(layers) => layers.clone(),
            Self::Wildcard(Copper) => range(0, copper.len() - 1),
            Self::Wildcard(UserDrawings) => [class(UserDrawings, Unpaired)].into_iter().collect(),
            Self::Wildcard(f) => [class(*f, Top), class(*f, Bottom)].into_iter().collect(),
            Self::Range { from, to } => range(index(*from)?, index(*to)?),
        };
        if members.is_empty() {
            return Err(invalid("A restriction requires a non-empty layer span"));
        }
        let mut result = ResolvedSpan::default();
        for member in members {
            let position = match (back, member.relative_position) {
                (true, Top) => Bottom,
                (true, Bottom) => Top,
                (true, Inner(n)) if n > 0 && n < copper.len() - 1 => Inner(copper.len() - 1 - n),
                (_, p) => p,
            };
            let bottom = position == Bottom;
            let id = match member.function {
                Copper => Some(copper[index(member)?]),
                UserDrawings if position == Unpaired => None,
                UserDrawings => return Err(invalid("User documentation is unpaired")),
                _ if !matches!(position, Top | Bottom) => {
                    return Err(invalid("A surface function requires a face"));
                }
                Paste | Mask => {
                    let capability =
                        process.ok_or_else(|| invalid("Missing process face associations"))?;
                    capability.validate(stack)?;
                    let face = if bottom {
                        &capability.back
                    } else {
                        &capability.front
                    };
                    let id = if member.function == Mask {
                        face.mask_layer
                    } else {
                        face.paste_layer
                    };
                    if id.is_none() && !matches!(self, Self::Wildcard(_)) {
                        return Err(invalid("Declared process face has no matching layer"));
                    }
                    id
                }
                Assembly => stack
                    .layers
                    .iter()
                    .find(|l| {
                        l.layer_type == StackupLayerType::Artwork(ArtworkFunction::assembly(bottom))
                    })
                    .map(|l| l.id),
                // These memberships describe a surface role. A deposit or annotation
                // does not require a fabricated board layer with a borrowed numeric ID.
                Adhesive | Silkscreen => None,
            };
            if let Some(id) = id {
                result.board_layers.insert(id);
            }
            if position == Top || position == Bottom {
                result
                    .component_faces
                    .insert(if bottom { last } else { first });
            }
            result.functions.insert(class(member.function, position));
        }
        Ok(result)
    }
}
