//! Python wrapper for normalized compression distance.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::IntoPyObjectExt;

use strsimpy_core as core;

fn parse_compressor(name: &str) -> PyResult<core::normalized_compression_distance::Compressor> {
    match name {
        "rle" => Ok(core::normalized_compression_distance::Compressor::Rle),
        _ => Err(PyValueError::new_err(format!(
            "unknown compressor: {name:?} (expected \"rle\")"
        ))),
    }
}

fn compressor_name(compressor: core::normalized_compression_distance::Compressor) -> &'static str {
    match compressor {
        core::normalized_compression_distance::Compressor::Rle => "rle",
    }
}

#[pyclass(module = "strsimpy.normalized_compression_distance")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalizedCompressionDistance {
    compressor: core::normalized_compression_distance::Compressor,
}

#[pymethods]
impl NormalizedCompressionDistance {
    #[new]
    #[pyo3(signature = (compressor="rle"))]
    fn new(compressor: &str) -> PyResult<Self> {
        Ok(Self {
            compressor: parse_compressor(compressor)?,
        })
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (
            py.get_type::<NormalizedCompressionDistance>(),
            (compressor_name(self.compressor),),
        )
            .into_py_any(py)
    }

    #[getter]
    fn compressor(&self) -> &'static str {
        compressor_name(self.compressor)
    }

    fn distance(&self, s0: &str, s1: &str) -> f64 {
        core::normalized_compression_distance::distance(s0, s1, self.compressor)
    }
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<NormalizedCompressionDistance>()?;
    Ok(())
}
