use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::ir::geometry::Polygon;
use crate::pool::{Footprint, Package, Pad};

pub(super) fn eagle_body_package(package_uuid: Uuid, name: String) -> Package {
    Package {
        uuid: package_uuid,
        name,
        package_family: None,
        package_code: None,
        mounting_type: None,
        stackup_requirement: None,
        body_dimensions: None,
        terminals: HashMap::new(),
        pads: HashMap::new(),
        courtyard: Polygon {
            vertices: Vec::new(),
            closed: true,
        },
        silkscreen: Vec::new(),
        models_3d: Vec::new(),
        body_height_nm: None,
        body_height_mounted_nm: None,
        tags: HashSet::new(),
    }
}

pub(super) fn eagle_footprint(
    footprint_uuid: Uuid,
    package_uuid: Uuid,
    name: String,
    pads: HashMap<Uuid, Pad>,
    silkscreen: Vec<crate::pool::Primitive>,
) -> Footprint {
    Footprint {
        fabrication: Default::default(),
        dimensions: Vec::new(),
        uuid: footprint_uuid,
        name,
        package: package_uuid,
        pads,
        courtyard: Polygon {
            vertices: Vec::new(),
            closed: true,
        },
        silkscreen,
        fab: Vec::new(),
        assembly: Vec::new(),
        mechanical: Vec::new(),
        models_3d: Vec::new(),
        standards_basis: None,
        ipc_basis: None,
        process_aperture_policy: Some("import_preserved".to_string()),
        process_basis: None,
        drawings: Vec::new(),
        additional_courtyards: Vec::new(),
        pour_keepouts: Vec::new(),
        mounting_holes: Vec::new(),
        stencil_windows: Vec::new(),
        mask_openings: Vec::new(),
        tags: HashSet::new(),
    }
}
