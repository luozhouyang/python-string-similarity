//! Python wrappers for edit-based metrics that are not available in the
//! original pure-Python API: MLIPNS, StrCmp95 and
//! Ratcliff-Obershelp.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::IntoPyObjectExt;

use strsimpy_core as core;

#[allow(clippy::upper_case_acronyms)]
#[pyclass(module = "strsimpy.mlipns")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MLIPNS {
    threshold: f64,
    max_mismatches: usize,
}

#[pymethods]
impl MLIPNS {
    #[new]
    #[pyo3(signature = (threshold=0.25, max_mismatches=2))]
    fn new(threshold: f64, max_mismatches: usize) -> PyResult<Self> {
        if !threshold.is_finite() || !(0.0..=1.0).contains(&threshold) {
            return Err(PyValueError::new_err(
                "threshold must be finite and between 0 and 1",
            ));
        }
        Ok(Self {
            threshold,
            max_mismatches,
        })
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (
            py.get_type::<MLIPNS>(),
            (self.threshold, self.max_mismatches),
        )
            .into_py_any(py)
    }

    #[getter]
    fn threshold(&self) -> f64 {
        self.threshold
    }

    #[getter]
    fn max_mismatches(&self) -> usize {
        self.max_mismatches
    }

    fn similarity(&self, s0: &str, s1: &str) -> f64 {
        core::mlipns::similarity(s0, s1, self.threshold, self.max_mismatches)
    }

    fn distance(&self, s0: &str, s1: &str) -> f64 {
        core::mlipns::distance(s0, s1, self.threshold, self.max_mismatches)
    }
}

#[pyclass(module = "strsimpy.strcmp95")]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StrCmp95 {
    long_strings: bool,
}

#[pymethods]
impl StrCmp95 {
    #[new]
    #[pyo3(signature = (long_strings=false))]
    fn new(long_strings: bool) -> Self {
        Self { long_strings }
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (py.get_type::<StrCmp95>(), (self.long_strings,)).into_py_any(py)
    }

    #[getter]
    fn long_strings(&self) -> bool {
        self.long_strings
    }

    fn similarity(&self, s0: &str, s1: &str) -> f64 {
        core::strcmp95::similarity(s0, s1, self.long_strings)
    }

    fn distance(&self, s0: &str, s1: &str) -> f64 {
        core::strcmp95::distance(s0, s1, self.long_strings)
    }
}

#[pyclass(module = "strsimpy.ratcliff_obershelp")]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RatcliffObershelp;

#[pymethods]
impl RatcliffObershelp {
    #[new]
    fn new() -> Self {
        Self
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (py.get_type::<RatcliffObershelp>(), ()).into_py_any(py)
    }

    fn similarity(&self, s0: &str, s1: &str) -> f64 {
        core::ratcliff_obershelp::similarity(s0, s1)
    }

    fn distance(&self, s0: &str, s1: &str) -> f64 {
        core::ratcliff_obershelp::distance(s0, s1)
    }
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<MLIPNS>()?;
    module.add_class::<StrCmp95>()?;
    module.add_class::<RatcliffObershelp>()?;
    Ok(())
}
