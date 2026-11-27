//! Authoring commands for closed Symbol body geometry.
use crate::*;

#[derive(clap::Args)]
pub(crate) struct ProjectAddPoolSymbolPolygonArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// Project-local pool path; defaults to pool
    #[arg(long, default_value = "pool")]
    pub(crate) pool: String,
    /// Symbol UUID
    #[arg(long = "symbol")]
    pub(crate) symbol_uuid: Uuid,
    /// Vertices as x,y pairs separated by semicolons: x,y;x,y;x,y
    #[arg(long)]
    pub(crate) vertices: String,
    /// Whether the primitive is closed polygon geometry; false authors a polyline
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub(crate) closed: bool,
    /// Stroke width in nanometers
    #[arg(long = "width-nm")]
    pub(crate) width_nm: i64,
    /// Fill the interior of the closed Symbol body.
    #[arg(long)]
    pub(crate) filled: bool,
}

#[derive(clap::Args)]
pub(crate) struct ProjectAddPoolSymbolRectArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// Project-local pool path; defaults to pool
    #[arg(long, default_value = "pool")]
    pub(crate) pool: String,
    /// Symbol UUID
    #[arg(long = "symbol")]
    pub(crate) symbol_uuid: Uuid,
    /// Rectangle minimum X coordinate in nanometers
    #[arg(long = "min-x-nm")]
    pub(crate) min_x_nm: i64,
    /// Rectangle minimum Y coordinate in nanometers
    #[arg(long = "min-y-nm")]
    pub(crate) min_y_nm: i64,
    /// Rectangle maximum X coordinate in nanometers
    #[arg(long = "max-x-nm")]
    pub(crate) max_x_nm: i64,
    /// Rectangle maximum Y coordinate in nanometers
    #[arg(long = "max-y-nm")]
    pub(crate) max_y_nm: i64,
    /// Stroke width in nanometers
    #[arg(long = "width-nm")]
    pub(crate) width_nm: i64,
    /// Fill the interior of the closed Symbol body.
    #[arg(long)]
    pub(crate) filled: bool,
}

#[derive(clap::Args)]
pub(crate) struct ProjectAddPoolSymbolCircleArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// Project-local pool path; defaults to pool
    #[arg(long, default_value = "pool")]
    pub(crate) pool: String,
    /// Symbol UUID
    #[arg(long = "symbol")]
    pub(crate) symbol_uuid: Uuid,
    /// Circle center X coordinate in nanometers
    #[arg(long = "center-x-nm")]
    pub(crate) center_x_nm: i64,
    /// Circle center Y coordinate in nanometers
    #[arg(long = "center-y-nm")]
    pub(crate) center_y_nm: i64,
    /// Circle radius in nanometers
    #[arg(long = "radius-nm")]
    pub(crate) radius_nm: i64,
    /// Stroke width in nanometers
    #[arg(long = "width-nm")]
    pub(crate) width_nm: i64,
    /// Fill the interior of the closed Symbol body.
    #[arg(long)]
    pub(crate) filled: bool,
}
