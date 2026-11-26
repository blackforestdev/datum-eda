use clap::Subcommand;
use std::path::PathBuf;

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum ReplacementPolicyArg {
    Package,
    Part,
}

#[derive(Subcommand)]
pub(crate) enum PoolCommands {
    /// Migrate selected sources into a new native SQLite library; keep originals
    Migrate {
        destination: PathBuf,
        /// Add missing footprint closures from a staged native library to an existing workspace
        #[arg(long, conflicts_with_all = ["resume", "bundled", "footprints", "native_pools", "projects", "actor", "purpose"])]
        add_missing_from: Option<PathBuf>,
        /// Restore source geometry in existing footprints and their padstacks from verified source records
        #[arg(long, requires = "add_missing_from")]
        refresh_source_geometry: bool,
        /// Report missing footprints, exact repair changes and affected users without writing
        #[arg(
            long,
            requires = "add_missing_from",
            conflicts_with = "refresh_source_geometry"
        )]
        preview_source_geometry: bool,
        /// Resume the existing private checkpoint for this destination
        #[arg(long)]
        resume: bool,
        #[arg(long)]
        bundled: bool,
        #[arg(long = "footprints")]
        footprints: Vec<PathBuf>,
        #[arg(long = "native-pool")]
        native_pools: Vec<PathBuf>,
        #[arg(long = "project")]
        projects: Vec<PathBuf>,
        #[arg(long, required_unless_present_any = ["resume", "add_missing_from"])]
        actor: Option<String>,
        #[arg(long, required_unless_present_any = ["resume", "add_missing_from"])]
        purpose: Option<String>,
        /// Checkpoints per request; still bounded by the engine host policy
        #[arg(long, default_value_t = 64)]
        batch_size: usize,
    },
    /// Measure explicitly selected migration sources without writing a library
    MigrationPreflight {
        /// Explicitly install a fresh finite host policy from these measurements
        #[arg(long)]
        install_host_policy: bool,
        /// Include the shipped native symbol bundle
        #[arg(long)]
        bundled: bool,
        /// Existing installed footprint directory, using the supported converter
        #[arg(long = "footprints")]
        footprints: Vec<PathBuf>,
        /// Existing native pool directory
        #[arg(long = "native-pool")]
        native_pools: Vec<PathBuf>,
        /// Existing project whose current native pool is included explicitly
        #[arg(long = "project")]
        projects: Vec<PathBuf>,
        /// Recorded migration actor, used to measure actual metadata size
        #[arg(long)]
        actor: String,
        /// Recorded migration purpose, used to measure actual metadata size
        #[arg(long)]
        purpose: String,
    },
    /// Read or author a persistent native library through the engine service
    #[command(
        after_help = "Store requests use a JSON object with an action: initialize, import, inspect, search, get, history, revise, retire, undo, redo, or backup. Every request identifies store_id; writes also identify request_id and expected_generation (except initialize).\n\nExample search request:\n  {\"action\":\"search\",\"store_id\":\"<store UUID>\",\"query\":\"resistor\",\"offset\":0,\"limit\":20}\n\nWith --project, requests prepare existing project proposals. Use --preview to inspect without creating a proposal. Acquisition uses {\"action\":\"acquire\",\"request\":{\"store_id\":...,\"expected_generation\":...,\"expected_catalog\":...,\"roots\":[...]}}; the positional path supplies its source. Acquisition retains candidates; a separate adopt_selection proposal changes the active revision. Existing adopt_profile and adopt_selection requests use the engine library-change schema. For a placed physical component, inspect its existing correspondence first with --project --preview and {\"action\":\"inspect_geometry_selection\",\"request\":{\"expected_catalog\":...,\"selected\":...}}; pass the returned physical_geometry into adopt_selection. Inspection supplies review inputs, never a commit certificate. Without --preview or --apply, project changes create a draft proposal. Explicit --apply uses the existing manual CLI native commit path and rejects Tool/Assistant origin; it never silently falls back from a proposal failure. Reviewed physical proposals currently refuse their metadata wrapper, so manual physical adoption uses explicit --apply after correspondence and preview review. Review other proposals through the proposal commands."
    )]
    Store {
        /// Native library SQLite file; separate from project pool directories
        path: PathBuf,
        /// Engine library request JSON (queries or guarded workspace writes)
        #[arg(long)]
        request: PathBuf,
        /// Prepare a project library proposal instead of a store request
        #[arg(long)]
        project: Option<PathBuf>,
        /// Inspect the prepared project change without creating a proposal
        #[arg(long, requires = "project")]
        preview: bool,
        /// Apply a manual project change through the canonical native journal
        #[arg(long, requires = "project", conflicts_with = "preview")]
        apply: bool,
    },
    /// Print the shipped symbol library's attribution, license and design exception
    License,
    /// Search for parts
    Search {
        /// Search query
        query: String,

        /// Eagle library files to load into the in-memory pool for this search
        #[arg(long = "library", required = true)]
        libraries: Vec<PathBuf>,
    },
}
