// installed_share.rs — the install directory, the installed share and the model directories.

mod install_dir;
mod mootai_executable;
mod share_dir;
mod models_dir;
mod configured_models_dir;
mod configured_model_dir;
mod model_search_dirs;
mod current_executable;

pub use install_dir::install_dir;
pub use mootai_executable::mootai_executable;
pub use share_dir::share_dir;
pub use models_dir::models_dir;
pub use configured_models_dir::configured_models_dir;
pub use configured_model_dir::configured_model_dir;
pub use model_search_dirs::model_search_dirs;
pub use current_executable::current_executable;
