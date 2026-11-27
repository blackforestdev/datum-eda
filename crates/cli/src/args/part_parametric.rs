use crate::*;

#[derive(clap::Args)]
pub(crate) struct ProjectSetPoolPartParametricArgs {
    /// Project root directory
    pub(crate) path: PathBuf,
    /// Project-local pool path; defaults to pool
    #[arg(long, default_value = "pool")]
    pub(crate) pool: String,
    /// Part UUID
    #[arg(long = "part")]
    pub(crate) part_uuid: Uuid,
    /// Merge listed parameters or replace the full parametric map
    #[arg(long, default_value = "merge")]
    pub(crate) mode: String,
    /// Parametric entry as key=value; repeat for multiple parameters
    #[arg(long = "param", required_unless_present = "typed_params")]
    pub(crate) params: Vec<String>,
    /// Engineering parameter as key=JSON with shape and definition_source
    #[arg(long = "typed-param")]
    pub(crate) typed_params: Vec<String>,
}
