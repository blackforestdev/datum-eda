use crate::*;

#[derive(clap::Args)]
pub(crate) struct ProjectPlaceBoardComponentArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// Part UUID
    #[arg(long = "part")]
    pub(crate) part_uuid: Uuid,
    /// Package UUID
    #[arg(long = "package")]
    pub(crate) package_uuid: Uuid,
    /// Reference designator
    #[arg(long)]
    pub(crate) reference: String,
    /// Value text
    #[arg(long)]
    pub(crate) value: String,
    /// X coordinate in nm
    #[arg(long = "x-nm")]
    pub(crate) x_nm: i64,
    /// Y coordinate in nm
    #[arg(long = "y-nm")]
    pub(crate) y_nm: i64,
    /// Layer identifier
    #[arg(long)]
    pub(crate) layer: i32,
}

#[derive(clap::Args)]
pub(crate) struct ProjectEditFootprintElementArgs {
    pub(crate) path: PathBuf,
    #[arg(long)]
    pub(crate) component: Uuid,
    #[arg(long)]
    pub(crate) element: Uuid,
    /// A typed layer reassignment or text override. Use null to clear it.
    #[arg(long)]
    pub(crate) edit: String,
}

#[derive(clap::Args)]
pub(crate) struct ProjectMoveBoardComponentArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// Component UUID
    #[arg(long = "component")]
    pub(crate) component_uuid: Uuid,
    /// X coordinate in nm
    #[arg(long = "x-nm")]
    pub(crate) x_nm: i64,
    /// Y coordinate in nm
    #[arg(long = "y-nm")]
    pub(crate) y_nm: i64,
}
