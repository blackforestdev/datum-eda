//! Native engine-to-shared-adapter identity, projection and refusal proofs.
#[path = "support/native_selection_fixture.rs"]
mod fixture;
use datum_gui_protocol::selection_resolution::{
    NativeSelectionResolution as Native, SelectionAuthority, SelectionResolutionError,
};
use datum_gui_protocol::{
    AuthoredSelectionClass as Class, AuthoredSelectionIdentity as Identity,
    SelectionSubject as Subject,
};
use eda_engine::{
    api::native_write::{self, electrical, schematic_sheets},
    ir::geometry::Point,
    schematic::{Bus, BusEntry, SheetDefinition, SheetInstance},
    substrate::*,
};
use fixture::*;
use std::collections::BTreeSet;
fn identity(class: Class, n: u128, path: &[Id]) -> Identity {
    Identity {
        class,
        id: id(n),
        instance_path: path.into(),
    }
}
fn declaration(n: u128, reps: BTreeSet<ElectricalOccurrence>) -> ElectricalIdentityRecord {
    ElectricalIdentityRecord {
        id: id(n),
        object_revision: ObjectRevision(0),
        identity: ElectricalIdentity::Bus {
            scalar_declarations: Default::default(),
            name: "same".into(),
            scalar_nets: BTreeSet::new(),
            representations: reps,
            retired: false,
        },
    }
}
fn occurrence(class: &str, n: u128, path: &[Id]) -> ElectricalOccurrence {
    ElectricalOccurrence {
        class: class.into(),
        source_id: id(n),
        instance_path: path.into(),
    }
}
fn create(f: &mut Fixture, record: ElectricalIdentityRecord) {
    let write =
        electrical::build_create_electrical_identity(&f.model, provenance(), record).unwrap();
    native_write::commit_prepared(&mut f.model, &f.root, write).unwrap();
}

#[test]
fn schematic_bus_declarations_remain_in_electrical_evidence_without_graphical_members() {
    let mut f = Fixture::new("native-bus-declarations");
    let write = (native_write::registry::find_native_write_verb("datum.schematic.create_bus").unwrap().build)(
        &native_write::registry::NativeWriteContext { model: &f.model, project_root: &f.root },
        provenance(),
        serde_json::json!({"sheet":f.sheet,"name":"NEW_BUS","members":["NEW_A","NEW_B"],"points":[{"x":0,"y":0},{"x":1000,"y":0}]}),
    ).unwrap();
    let drawing = write.primary_object_id.unwrap();
    native_write::commit_prepared(&mut f.model, &f.root, write).unwrap();
    let files = f.source_bytes();
    let native = Native::capture(&f.model).unwrap();
    let bus = f
        .model
        .electrical_identities
        .values()
        .find(|r| matches!(&r.identity, ElectricalIdentity::Bus { .. }))
        .unwrap()
        .id;
    let projection = native.resolve(&Subject::Bus(bus)).unwrap();
    assert_eq!(
        projection.members,
        BTreeSet::from([Identity {
            class: Class::BusSection,
            id: drawing,
            instance_path: vec![]
        }])
    );
    assert!(projection.related.is_empty());
    let electrical = projection.electrical.unwrap();
    assert_eq!(
        electrical
            .related
            .iter()
            .filter(|o| o.class == "net_declarations")
            .count(),
        2
    );
    assert_eq!(electrical.related_subjects.len(), 2);
    assert_eq!(f.source_bytes(), files);
}

#[test]
fn native_board_run_keeps_complete_owned_projection_and_separate_faults() {
    let mut f = Fixture::new("native-board-adapter");
    f.line(id(1), Point::new(0, 0), Point::new(10, 0));
    f.line(id(2), Point::new(10, 0), Point::new(20, 0));
    f.line(id(3), Point::new(100, 0), Point::new(110, 0));
    let foreign = eda_engine::board::Net::new(id(906), "foreign", Id::nil());
    let write =
        native_write::board_routing::build_place_board_net(&f.model, provenance(), &foreign)
            .unwrap();
    native_write::commit_prepared(&mut f.model, &f.root, write).unwrap();
    let cross = eda_engine::board::Track::straight(
        id(4),
        foreign.uuid,
        Point::new(5, -10),
        Point::new(5, 10),
        2,
        1,
    );
    f.commit([Operation::CreateBoardTrack {
        track_id: cross.uuid,
        track: serde_json::to_value(cross).unwrap(),
    }]);
    let files = f.source_bytes();
    let resolver = Native::capture(&f.model).unwrap();
    let subject = resolver
        .acquire_run(identity(Class::Track, 1, &[]), None)
        .unwrap();
    let projection = resolver.resolve(&subject).unwrap();
    let Subject::Run(run_subject) = &subject else {
        panic!("expected Run");
    };
    // Board-local assignment is not a canonical Net binding. This fixture has
    // no authored relationship, so widening must not reuse run.board_net.
    assert!(matches!(
        resolver.widen_run(run_subject),
        Err(SelectionResolutionError::Engine(
            ElectricalQueryFailure::UnavailableAssignment { .. }
        ))
    ));
    assert_eq!(projection.project, f.model.project.project_id);
    assert_eq!(projection.revision, f.model.model_revision);
    assert_eq!(
        projection.members,
        BTreeSet::from([
            identity(Class::Track, 1, &[]),
            identity(Class::Track, 2, &[])
        ])
    );
    let run = projection.board_run.clone().unwrap();
    assert_eq!(run.board_net, f.net);
    assert_eq!(run.contact_evidence.unwrap().len(), 1);
    assert!(!projection.source_basis.is_empty());
    Fixture::assert_bytes(&files);
    assert!(matches!(
        resolver.acquire_run(identity(Class::Pad, 1, &[]), None),
        Err(SelectionResolutionError::InvalidSubject(_))
    ));
    assert!(matches!(
        resolver.acquire_run(identity(Class::Track, 1, &[id(999)]), None),
        Err(SelectionResolutionError::Engine(
            ElectricalQueryFailure::InvalidOccurrence { .. }
        ))
    ));
    let reopened = Native::capture(&f.reopen()).unwrap();
    assert_eq!(reopened.members(&subject).unwrap(), projection.members);
    assert_eq!(reopened.resolve(&subject).unwrap(), projection);
}

#[test]
fn native_bus_owned_entries_are_projection_not_extra_subject_members_or_scalar_wires() {
    let mut f = Fixture::new("native-bus-adapter");
    let buses = [(1, 0, 10), (2, 10, 20), (3, 100, 110), (4, 20, 30)];
    let mut operations = vec![];
    for (n, a, b) in buses {
        let spine = Bus {
            uuid: id(n),
            name: "same".into(),
            members: vec![],
            segments: vec![Point::new(a, 0), Point::new(b, 0)],
        };
        operations.push(Operation::CreateSchematicBus {
            sheet_id: f.sheet,
            bus_id: id(n),
            bus: serde_json::to_value(spine).unwrap(),
        });
    }
    let entry = BusEntry {
        member_declaration: None,
        uuid: id(5),
        bus: id(2),
        wire: None,
        position: Point::new(15, 0),
        size: Point::new(5, 5),
    };
    operations.push(Operation::CreateSchematicBusEntry {
        sheet_id: f.sheet,
        bus_entry_id: entry.uuid,
        bus_entry: serde_json::to_value(entry).unwrap(),
    });
    f.commit(operations);
    create(
        &mut f,
        declaration(800, [1, 2, 3].map(|n| occurrence("buses", n, &[])).into()),
    );
    create(
        &mut f,
        declaration(801, BTreeSet::from([occurrence("buses", 4, &[])])),
    );
    let files = f.source_bytes();
    let native = Native::capture(&f.model).unwrap();
    let subject = native
        .acquire_run(identity(Class::BusSection, 1, &[]), None)
        .unwrap();
    let projection = native.resolve(&subject).unwrap();
    let Subject::Run(run_subject) = &subject else {
        panic!("expected Run");
    };
    let widened = native.widen_run(run_subject).unwrap();
    assert_eq!(widened, Subject::Bus(id(800)));
    assert_eq!(
        native.members(&widened).unwrap(),
        [1, 2, 3]
            .map(|n| identity(Class::BusSection, n, &[]))
            .into()
    );
    assert_eq!(
        projection.members,
        BTreeSet::from([
            identity(Class::BusSection, 1, &[]),
            identity(Class::BusSection, 2, &[])
        ])
    );
    let run = projection.bus_run.unwrap();
    assert_eq!(run.contacts.len(), 1);
    assert_eq!(run.contacts.first().unwrap().foreign_bus, id(801));
    assert!(
        run.membership
            .owned
            .contains(&occurrence("bus_entries", 5, &[]))
    );
    assert_eq!(projection.electrical.unwrap().owned, run.membership.owned);
    assert_eq!(native.members(&Subject::Bus(id(800))).unwrap().len(), 3);
    let schematic = datum_gui_protocol::project_native_schematic_scene(&f.model, &f.root)
        .unwrap()
        .unwrap();
    let mut board = datum_gui_protocol::load_fixture_workspace_state().scene;
    board.project_uuid = f.model.project.project_id.to_string();
    board.source_revision = f.model.model_revision.0.clone();
    board.board_uuid = f.board.to_string();
    let view = datum_gui_protocol::selection_view::build_selection_view(
        &f.model,
        &native,
        widened,
        &board,
        Some(&schematic),
        |_| true,
    )
    .unwrap();
    let entry = schematic
        .board_graphics
        .iter()
        .find(|g| g.source_object_uuid == id(5).to_string())
        .unwrap();
    let owner = identity(Class::BusSection, 2, &[]);
    assert_eq!(
        view.presentation_owner(
            &schematic,
            datum_gui_protocol::PaneContent::Schematic,
            &entry.object_id
        ),
        Some(&owner)
    );
    assert_eq!(
        view.authored_anchor(&owner),
        Some(datum_gui_protocol::PointNm { x: 10, y: 0 })
    );
    assert_eq!(
        view.members.len(),
        3,
        "entry remains presentation, not a fourth authored member"
    );
    assert!(
        schematic
            .board_graphics
            .iter()
            .filter(|g| g.source_object_uuid == id(4).to_string())
            .all(|g| !view.selected_key(
                &schematic,
                datum_gui_protocol::PaneContent::Schematic,
                &g.object_id
            ))
    );

    Fixture::assert_bytes(&files);
}

#[test]
fn native_shared_identity_preserves_repeated_sheet_paths_and_source_domains() {
    let mut f = Fixture::new("native-source-occurrences");
    let text = eda_engine::schematic::SchematicText {
        height_nm: None,
        uuid: id(1),
        text: "same".into(),
        position: Point::zero(),
        rotation: 0,
    };
    let board_text:eda_engine::board::BoardText=serde_json::from_value(serde_json::json!({"uuid":id(2),"text":"same","position":{"x":0,"y":0},"rotation":0,"layer":3})).unwrap();
    f.commit([
        Operation::CreateSchematicText {
            sheet_id: f.sheet,
            text_id: text.uuid,
            text: serde_json::to_value(text).unwrap(),
        },
        Operation::CreateBoardText {
            text_id: board_text.uuid,
            text: serde_json::to_value(board_text).unwrap(),
        },
    ]);
    let definition = SheetDefinition {
        uuid: id(700),
        root_sheet: f.sheet,
        name: "same".into(),
    };
    let write = schematic_sheets::build_create_schematic_definition(
        &f.model,
        provenance(),
        f.schematic,
        definition.uuid,
        "definitions/source.json",
        serde_json::to_value(definition).unwrap(),
    )
    .unwrap();
    native_write::commit_prepared(&mut f.model, &f.root, write).unwrap();
    for n in [701, 702] {
        let instance = SheetInstance {
            uuid: id(n),
            definition: id(700),
            parent_sheet: None,
            name: "same".into(),
            position: Point::zero(),
            ports: vec![],
        };
        let write = schematic_sheets::build_create_schematic_sheet_instance(
            &f.model,
            provenance(),
            f.schematic,
            instance.uuid,
            serde_json::to_value(instance).unwrap(),
        )
        .unwrap();
        native_write::commit_prepared(&mut f.model, &f.root, write).unwrap();
    }
    let native = Native::capture(&f.model).unwrap();
    let a = identity(Class::SchematicText, 1, &[id(701)]);
    let b = identity(Class::SchematicText, 1, &[id(702)]);
    assert_ne!(a, b);
    assert!(native.authored_contains(&a));
    assert!(native.authored_contains(&b));
    assert!(!native.authored_contains(&identity(Class::SchematicText, 1, &[])));
    assert!(native.authored_contains(&identity(Class::BoardText, 2, &[])));
    assert!(!native.authored_contains(&identity(Class::SchematicText, 2, &[])));
    let subject = Subject::Compound(
        datum_gui_protocol::CompoundSelection::new([a.clone(), b.clone()], Some(a.clone()))
            .unwrap(),
    );
    assert_eq!(native.members(&subject).unwrap(), BTreeSet::from([a, b]));
    let outline = Identity {
        class: Class::BoardOutline,
        id: f.board,
        instance_path: vec![],
    };
    assert!(native.authored_contains(&outline));
    assert_eq!(
        serde_json::from_slice::<Subject>(&serde_json::to_vec(&subject).unwrap()).unwrap(),
        subject
    );
}

#[test]
fn native_binding_failure_is_not_empty_membership_or_deletion() {
    let mut f = Fixture::new("native-binding-refusal");
    let track = f.line(id(1), Point::new(0, 0), Point::new(10, 0));
    let logical = ElectricalIdentityRecord {
        id: id(800),
        object_revision: ObjectRevision(0),
        identity: ElectricalIdentity::Net {
            anchor: occurrence("tracks", 1, &[]),
            anchor_reason: NetAnchorReason::Authored,
            retired: false,
            predecessors: BTreeSet::new(),
        },
    };
    create(&mut f, logical);
    let relation = ElectricalIdentityRecord {
        id: id(801),
        object_revision: ObjectRevision(0),
        identity: ElectricalIdentity::NetRelationship {
            logical_net: id(800),
            board_net: Some(RevisionedRef {
                object_id: f.net,
                object_revision: f.model.objects[&f.net].object_revision,
            }),
            intent: NetRelationshipIntent::BoardOnly,
            evidence: vec![],
        },
    };
    create(&mut f, relation);
    let good = Native::capture(&f.model).unwrap();
    let subject = Subject::GlobalNet(id(800));
    let local = good
        .acquire_run(identity(Class::Track, 1, &[]), None)
        .unwrap();
    let Subject::Run(run) = &local else {
        panic!("expected Run");
    };
    assert_ne!(id(800), f.net);
    assert_eq!(good.widen_run(run).unwrap(), subject);
    assert_eq!(
        good.semantic_subject_for_origin(&identity(Class::Track, 1, &[]))
            .unwrap(),
        subject
    );
    assert_eq!(
        good.members(&subject).unwrap(),
        BTreeSet::from([identity(Class::Track, 1, &[])])
    );
    let origin = identity(Class::Track, 1, &[]);
    let menu = datum_gui_protocol::selection_menu::SelectionMenu::capture(
        &good,
        vec![(origin.clone(), origin)],
        datum_gui_protocol::PointNm { x: 5, y: 0 },
        datum_gui_protocol::load_fixture_workspace_state()
            .ui
            .filters,
    );
    assert!(menu.items[2].unavailable.is_none());
    assert_eq!(
        datum_gui_protocol::selection_menu::resolve(&good, &menu.items[2].command).unwrap(),
        Some(subject.clone())
    );
    let mut relation = f.model.electrical_identities[&id(801)].clone();
    if let ElectricalIdentity::NetRelationship { intent, .. } = &mut relation.identity {
        *intent = NetRelationshipIntent::Pending;
    }
    let write =
        electrical::build_set_electrical_identity(&f.model, provenance(), relation).unwrap();
    native_write::commit_prepared(&mut f.model, &f.root, write).unwrap();
    let pending = Native::capture(&f.model).unwrap();
    assert!(matches!(
        pending.semantic_subject_for_origin(&identity(Class::Track, 1, &[])),
        Err(SelectionResolutionError::Engine(
            ElectricalQueryFailure::UnavailableBinding {
                status: NetCorrespondenceStatus::Pending,
                ..
            }
        ))
    ));
    assert!(matches!(
        pending.widen_run(run),
        Err(SelectionResolutionError::Engine(
            ElectricalQueryFailure::UnavailableBinding {
                status: NetCorrespondenceStatus::Pending,
                ..
            }
        ))
    ));
    assert_eq!(good.widen_run(run).unwrap(), subject);
    assert!(pending.derived_exists(&subject).unwrap());
    assert!(matches!(
        pending.members(&subject),
        Err(SelectionResolutionError::Engine(
            ElectricalQueryFailure::UnavailableBinding {
                status: NetCorrespondenceStatus::Pending,
                ..
            }
        ))
    ));
    assert_eq!(
        good.members(&subject).unwrap(),
        BTreeSet::from([identity(Class::Track, 1, &[])])
    );
    assert_eq!(track.uuid, id(1));
    f.undo();
    assert_eq!(
        Native::capture(&f.reopen())
            .unwrap()
            .members(&subject)
            .unwrap(),
        good.members(&subject).unwrap()
    );
}
