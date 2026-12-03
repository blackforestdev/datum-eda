//! Typed actions accepted by the native project edit client.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum NativeEditAction {
    MoveText {
        text: Uuid,
        sheet: Uuid,
        x_nm: i64,
        y_nm: i64,
        rotation_deg: Option<i32>,
    },
    Move {
        component: Uuid,
        x_nm: i64,
        y_nm: i64,
        #[serde(default)]
        quarter_turns: u8,
    },
    RotateBoardReference {
        component: Uuid,
        reference_element: Uuid,
    },
    MoveBoardReference {
        component: Uuid,
        reference_element: Uuid,
        local_position: crate::PointNm,
    },
    MoveLabel {
        label: Uuid,
        x_nm: i64,
        y_nm: i64,
    },
    MoveConnectivity {
        object: Uuid,
        wire_edit:
            Option<eda_engine::api::native_write::schematic_wire_edit_adapter::WireEditParams>,
        x_nm: i64,
        y_nm: i64,
    },
    MoveDesign {
        x_nm: i64,
        y_nm: i64,
    },
    MoveSymbols {
        x_nm: i64,
        y_nm: i64,
        rotation_deg: i32,
        mirrored: bool,
    },
    MoveSymbol {
        symbol: Uuid,
        x_nm: i64,
        y_nm: i64,
        #[serde(default)]
        rotation_deg: Option<i32>,
        #[serde(default)]
        mirrored: Option<bool>,
    },
    Undo {
        expected_tip: Uuid,
    },
    Redo {
        expected_tip: Uuid,
    },
    Save,
    Proposal,
    Schematic,
    Library,
    LibraryAcquire,
    BoardTransfer,
    BoardProcess {
        adopt: bool,
    },
    BoardRoute,
    DeleteBoardTrack {
        track: Uuid,
    },
    CreateBoardClearance,
    BoardZone,
    BoardOutline,
    PrepareBoardSources {
        board: Uuid,
    },
}

impl NativeEditAction {
    /// One exhaustive Move classification shared by every queue, view-guard
    /// and commit gate. The match is deliberately total with no wildcard so
    /// a new action variant fails compilation here instead of silently
    /// missing a gate (the run94 MoveConnectivity commit-gate omission).
    pub fn is_move(&self) -> bool {
        match self {
            Self::Move { .. }
            | Self::MoveBoardReference { .. }
            | Self::RotateBoardReference { .. }
            | Self::MoveSymbol { .. }
            | Self::MoveSymbols { .. }
            | Self::MoveDesign { .. }
            | Self::MoveText { .. }
            | Self::MoveLabel { .. }
            | Self::MoveConnectivity { .. } => true,
            Self::Undo { .. }
            | Self::Redo { .. }
            | Self::Save
            | Self::Proposal
            | Self::Schematic
            | Self::Library
            | Self::LibraryAcquire
            | Self::BoardProcess { .. }
            | Self::BoardTransfer
            | Self::CreateBoardClearance
            | Self::BoardRoute
            | Self::DeleteBoardTrack { .. }
            | Self::BoardOutline
            | Self::BoardZone
            | Self::PrepareBoardSources { .. } => false,
        }
    }
}
