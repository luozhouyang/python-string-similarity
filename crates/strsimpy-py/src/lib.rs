//! PyO3 bindings backing the `strsimpy` Python package.

mod algorithms;
mod alignment;
mod compression;
mod edit;
mod sift4;
mod token;
mod utils;
mod weighted;

use pyo3::prelude::*;

#[pymodule(gil_used = true)]
fn _strsimpy(module: &Bound<'_, PyModule>) -> PyResult<()> {
    algorithms::register(module)?;
    weighted::register(module)?;
    sift4::register(module)?;
    token::register(module)?;
    edit::register(module)?;
    alignment::register(module)?;
    compression::register(module)?;
    Ok(())
}
