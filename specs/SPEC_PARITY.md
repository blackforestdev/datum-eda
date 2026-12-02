# Spec Parity Contract

This file is the machine-checkable bridge between implemented code surfaces and
human specifications. It does not replace the domain specs. It records compact
inventories that must be updated when code changes an implemented surface.

The inventory source definitions live in `specs/spec_parity_manifest.json`.
The gate is `python3 scripts/check_spec_parity.py`, wired through
`scripts/run_drift_gates.sh`.

## Policy

- Specs remain authoritative for product intent and acceptance criteria.
- Code-derived inventories are authoritative for implemented surface shape.
- A change that adds, removes, or renames an implemented surface must update the
  relevant spec and refresh this inventory in the same change.
- The digest is over the sorted inventory item names, one per line.
- These counts are freeze points, not completion claims.

## Inventories

| Inventory | Owner Spec | Count | SHA256 |
|-----------|------------|-------|--------|
| `native_file_type_proposal` | `docs/reviews/workflow-delivery-rollout/native-file-types-proposal.md` | 1 | `22b9b7ad652330300f287f27ae3ef7ef7369fadad104043a7222086073739581` |
| `s5a_exact_thirty_proposal` | `docs/reviews/workflow-delivery-rollout/s5a/thirty-degree-proposal.md` | 1 | `d188f7708b95b54560f3c85aff4607fa1448e0963efbeacaa00aa95b8c5b7494` |
| `workflow_delivery_contract_instances` | `specs/WORKFLOW_DELIVERY_GATE_CONTRACT.md` | 6 | `a6a7114d0266bae6408f57949cf0ed65c317fcc8a91b71433d1f34a9916d4df5` |
| `workflow_delivery_environment_selections` | `docs/decisions/PRODUCT_MECHANICS_042_BROAD_WORKFLOW_DELIVERY_ENFORCEMENT.md` | 2 | `52776ee3874773fe795616e958a8d420def65bd5aeb622c7924707316ea92252` |
| `mcp_runtime_methods` | `specs/MCP_API_SPEC.md` | 192 | `81d718a3e4904c5f95ad123672d47713666a8aa055921fc7c592911cbfc27747` |
| `cli_project_commands` | `specs/PROGRAM_SPEC.md` | 292 | `c609a6dd8c334bd9ce2cff53c1b4d0924500a20f3f96a3a402dde85b39a5a19d` |
| `engine_text_modules` | `docs/gui/DATUM_TEXT_ENGINE_PHASE_2_IMPLEMENTATION_PLAN.md` | 11 | `1233903bce862aa7ef22879e67e8cbef3bae2bf5e823bff9e53f39b4735c8059` |
| `m7_text_visual_fixtures` | `docs/gui/DATUM_TEXT_ENGINE_FIDELITY_FIXTURES.md` | 5 | `990b4a0e4fd6bddc8a5e74b6f2ee5795f32800c2dafcc40dd31476c1515d64c8` |
| `workspace_crates` | `specs/PROGRESS.md` | 10 | `8f610e4e2a644b1a60bbf735eca22e1193b711eb4e2bb93ad959a9a477c1279c` |
| `daemon_dispatch_methods` | `specs/PROGRESS.md` | 45 | `066f29f5f3c2cdfa8c3ed405c8c1563f8e531cfc36bd09c6f9ee30436ad544ed` |
| `engine_api_pub_fns` | `specs/ENGINE_SPEC.md` | 347 | `3d1b703e31e7c9ebec7d8906d2dd37fdc5b8e2e27ccebef0d19ab3cc1782d825` |
| `standards_check_surface` | `specs/CHECKING_ARCHITECTURE_SPEC.md` | 29 | `56e6d1bca3d5e3245655ab9e4f5089013b0b1368156a4b7303aabd394550f2af` |
| `pool_library_surface` | `docs/contracts/LIBRARY_AUTHORING_TOOL_CONTRACT.md` | 115 | `2cbc95f1de4a410dbe6fb181eec5ffe4644afcc7ef946be8254c12fae893d1d2` |
| `erc_pin_taxonomy_surface` | `specs/ERC_SPEC.md` | 33 | `8f44622d66f182ef0d12cd5a49eb0033647eb56f1b277adc0645b5ae3033a8a9` |
| `schematic_connectivity_surface` | `specs/SCHEMATIC_CONNECTIVITY_SPEC.md` | 9 | `9e6f3473c2eea9b28598a7e8cf7b24c8b0fef6687ced07442e0bf9920f4e55ed` |
| `zone_fill_surface` | `specs/NATIVE_FORMAT_SPEC.md` | 19 | `0d9d4f46a6326aa551810d2f47ec11ada1fb4ed11712455d07d7320a1fa1ac84` |
| `gui_supervision_surface` | `specs/PROGRESS.md` | 15 | `0cb536712554560e63413ee1eba3424c0b7b190ad008317609423153402f2ef9` |
| `source_health_debt_surface` | `docs/SOURCE_HEALTH_POLICY.md` | 65 | `2906f7ccc7c3d37e4e41096a512776217e4b9a8c5c5e4dabf5fba236d254a0fa` |
| `project_fabrication_settings` | `specs/PROJECT_PREFERENCES_SPEC.md` | 5 | `379289fca80e75136432e0c37fa63bf32b2a55a889820cbf3740b22a9b319485` |
| `global_preferences_product_surface` | `specs/GLOBAL_PREFERENCES_PRODUCT_SURFACE_CONTRACT.md` | 227 | `92f922ba4dce0e737bd7b702ba2899cfccd4a8a707e620605706469ac06ef30e` |
| `global_preferences_acceptance_contract` | `specs/GLOBAL_PREFERENCES_PRODUCTION_ACCEPTANCE_CONTRACT.md` | 1 | `84ef7b2bbe0f4dac20c00683b990ee74c078978b0c4339772beec6e1dea1f68d` |
| `gui_performance_adoption_contract` | `specs/GUI_PERFORMANCE_IMPLEMENTATION_CONTRACT.md` | 2 | `29e36b6edfcb15a3c866db0b0b241ee8a55bec9b49eaacdce2e5d4ad5b36e22e` |
| `gui_performance_acceptance_draft` | `specs/GUI_PERFORMANCE_RECOVERY_PLAN.md` | 1 | `94558a23cd566aff4133851ec4fe17accca4d85e26eca0666844398cc15bf6fc` |

The PM041 delivery inventory tracks the pilot and prepared rollout infrastructure
contract-instance filenames. Its registered shapes are not validated by this
file-glob inventory; closed-shape and behavioral refusal proof belong to the
delivery validator. The infrastructure instance is specified in
`specs/WORKFLOW_DELIVERY_INFRASTRUCTURE_CONTRACT.md` under WDQ-I02.
These names and counts do not establish readiness, enrollment, proof or activation.

| `electrical_net_anchor_reasons` | `specs/NATIVE_FORMAT_SPEC.md` | 4 | `8bef70b763921f01889d515d5528bcc216eb758f6ccee1c12822631c9b621aae` |
| `electrical_identity_kinds` | `specs/NATIVE_FORMAT_SPEC.md` | 4 | `1bf0f7c8dcc77c45ab259d2a3f6a1ae75c1e4d91bd9152b63c3948621ccc49b5` |
| `electrical_net_intents` | `specs/NATIVE_FORMAT_SPEC.md` | 5 | `1d88a30b5bcb2f5d61e11ff8fef2bf1d96774ce948aeccf114d69a513887b501` |
| `electrical_bus_interfaces` | `specs/NATIVE_FORMAT_SPEC.md` | 2 | `d50413aabab0fca6591550379f84402ac6cbdceade981d4bde7a82777ba06ecc` |
| `electrical_source_shard_kinds` | `specs/NATIVE_FORMAT_SPEC.md` | 25 | `3bfec55e6893b8b2eacdbaa9e2f262f55a258b246cd454786acbbd6f13a24ac7` |
| `electrical_source_shard_taxa` | `specs/NATIVE_FORMAT_SPEC.md` | 23 | `1ff1a8ca056dd0775614cf993bda5db903ebe046397c86f3a9d07995085eee27` |
| `canonical_operation_kinds` | `specs/NATIVE_FORMAT_SPEC.md` | 147 | `53c80a257210cf1c96f46d32ae4c1dd72bc091beaa819e71c50741abdad1e00f` |
| `electrical_identity_source_schema` | `specs/NATIVE_FORMAT_SPEC.md` | 1 | `c60c0a32a9e73c4947f5b3dbff1f178c5dc9f1c81a1a8f5ac45a42aea666a1a9` |

| `shared_library_asset_contract` | `docs/decisions/PRODUCT_MECHANICS_066_SHARED_ENGINEERING_LIBRARY.md` | 1 | `29742f26cf94045aaaec39f02993d07e27082a821f5c5dfd2590361a383246b4` |
