use clap::Args;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Clone, Copy, clap::ValueEnum)]
pub(crate) enum BomEncoding {
    Grouped,
    PerReference,
}

#[derive(Args)]
pub(crate) struct ExportBomArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// IPC-2578 output encoding. With no encoding, export the existing placement CSV.
    #[arg(long, value_enum)]
    pub(crate) encoding: Option<BomEncoding>,
    /// Separate JSON array of purchasing observations, each with part UUID, manufacturer, mpn, source,
    /// as_of_unix_seconds and price {amount,currency}, stock or lifecycle.
    #[arg(long, requires = "encoding")]
    pub(crate) commercial_cache: Option<PathBuf>,
    /// Library containing qualification records for project-pinned Part revisions
    #[arg(long, requires = "encoding")]
    pub(crate) library_store: Option<PathBuf>,
    /// Output path
    #[arg(long = "out")]
    pub(crate) out: PathBuf,
    /// Optional variant overlay UUID used to filter fitted manufacturing rows
    #[arg(long)]
    pub(crate) variant: Option<Uuid>,
}

#[derive(Args)]
pub(crate) struct CompareBomArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// BOM CSV path to compare
    #[arg(long = "bom")]
    pub(crate) bom: PathBuf,
    /// Optional variant overlay UUID used to filter expected fitted rows
    #[arg(long)]
    pub(crate) variant: Option<Uuid>,
}

#[derive(Args)]
pub(crate) struct ValidateBomArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// BOM CSV path to validate
    #[arg(long = "bom")]
    pub(crate) bom: PathBuf,
    /// Optional variant overlay UUID used to filter expected fitted rows
    #[arg(long)]
    pub(crate) variant: Option<Uuid>,
}

#[derive(Args)]
pub(crate) struct InspectBomArgs {
    /// BOM CSV path to inspect
    pub(crate) path: PathBuf,
}

#[derive(Args)]
pub(crate) struct ExportPnpArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// Output CSV path
    #[arg(long = "out")]
    pub(crate) out: PathBuf,
    /// Optional variant overlay UUID used to filter fitted manufacturing rows
    #[arg(long)]
    pub(crate) variant: Option<Uuid>,
}

#[derive(Args)]
pub(crate) struct ComparePnpArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// PnP CSV path to compare
    #[arg(long = "pnp")]
    pub(crate) pnp: PathBuf,
    /// Optional variant overlay UUID used to filter expected fitted rows
    #[arg(long)]
    pub(crate) variant: Option<Uuid>,
}

#[derive(Args)]
pub(crate) struct ValidatePnpArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// PnP CSV path to validate
    #[arg(long = "pnp")]
    pub(crate) pnp: PathBuf,
    /// Optional variant overlay UUID used to filter expected fitted rows
    #[arg(long)]
    pub(crate) variant: Option<Uuid>,
}

#[derive(Args)]
pub(crate) struct InspectPnpArgs {
    /// PnP CSV path to inspect
    pub(crate) path: PathBuf,
}
