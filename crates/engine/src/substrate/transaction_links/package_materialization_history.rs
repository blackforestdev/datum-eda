//! Reconstruct the complete recorded placement preimage for managed physical updates.
use super::*;
pub(in crate::substrate) fn latest_package(
    prior: &[TransactionRecord],
    id: Uuid,
) -> Option<(Uuid, Value)> {
    let mut result = None;
    for op in prior.iter().flat_map(|t| &t.operations) {
        match op {
            Operation::CreateBoardPackage {
                package_id,
                package,
                materialized,
            } if *package_id == id => {
                result = Some((
                    serde_json::from_value(package["package"].clone()).ok()?,
                    source_payload(materialized)?,
                ))
            }
            Operation::SetBoardPackagePackage {
                package_id,
                package_ref_id,
                materialized,
                ..
            } if *package_id == id => {
                result = Some((*package_ref_id, source_payload(materialized)?))
            }
            Operation::MigratePlacedCourtyard {
                package_id,
                projection,
                install,
                ..
            } if *package_id == id => {
                let (_, payload) = result.as_mut()?;
                let fields = payload.as_object_mut()?;
                if *install {
                    if fields
                        .insert("component_courtyard_projections".into(), projection.clone())
                        .is_some()
                    {
                        return None;
                    }
                } else if fields.remove("component_courtyard_projections").as_ref()
                    != Some(projection)
                {
                    return None;
                }
            }
            Operation::DeleteBoardPackage { package_id, .. } if *package_id == id => result = None,
            _ => {}
        }
    }
    result
}
