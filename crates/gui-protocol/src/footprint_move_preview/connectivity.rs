//! Source geometry and attachment locks captured for a single connectivity move.
use super::*;

/// Immutable source/configuration of one qualified connectivity edit.
#[derive(Clone)]
pub enum ConnectivityMoveTarget {
    Wiring {
        basis: WireEditBasis,
        edit: WireEditParams,
        anchor: eda_engine::ir::geometry::Point,
        identity: crate::AuthoredSelectionIdentity,
        locked_members: std::collections::BTreeSet<Uuid>,
    },
    Junction(JunctionMoveBasis),
    Port {
        basis: PortMoveBasis,
        locked_members: std::collections::BTreeSet<Uuid>,
    },
}
impl ConnectivityMoveTarget {
    pub(super) fn id(&self) -> Uuid {
        match self {
            Self::Wiring { identity, .. } => identity.id,
            Self::Junction(basis) => basis.junction.uuid,
            Self::Port { basis, .. } => basis.port.uuid,
        }
    }
    pub(super) fn class(&self) -> crate::AuthoredSelectionClass {
        match self {
            Self::Wiring { identity, .. } => identity.class,
            Self::Junction(_) => crate::AuthoredSelectionClass::Junction,
            Self::Port { .. } => crate::AuthoredSelectionClass::Port,
        }
    }
    /// The anchor the engine verb's absolute destination applies to.
    pub(super) fn anchor(&self) -> eda_engine::ir::geometry::Point {
        match self {
            Self::Wiring { anchor, .. } => *anchor,
            Self::Junction(basis) => basis.junction.position,
            Self::Port { basis, .. } => basis.port.position,
        }
    }
}
pub(super) fn port_destination(
    basis: &PortMoveBasis,
    locked: &std::collections::BTreeSet<Uuid>,
    at: PointNm,
) -> Result<PortMoveDestination> {
    anyhow::ensure!(
        !locked.contains(&basis.port.uuid),
        "Selected Port is locked"
    );
    let moved = basis.destination_edit(eda_engine::ir::geometry::Point::new(at.x, at.y))?;
    anyhow::ensure!(
        moved.wires.iter().all(|wire| !locked.contains(&wire.uuid)),
        "A wire attached to the Port is locked"
    );
    Ok(moved)
}
