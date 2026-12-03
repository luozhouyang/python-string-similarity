//! Python wrappers for token-based metrics: Tversky, Tanimoto, Bag and
//! Monge-Elkan.

use std::collections::HashMap;

use pyo3::exceptions::{PyAttributeError, PyValueError};
use pyo3::prelude::*;
use pyo3::IntoPyObjectExt;

use strsimpy_core as core;

#[pyclass(module = "strsimpy.tversky")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tversky {
    k: usize,
    alpha: f64,
    beta: f64,
}

#[pymethods]
impl Tversky {
    #[new]
    #[pyo3(signature = (k=3, alpha=1.0, beta=1.0))]
    fn new(k: usize, alpha: f64, beta: f64) -> PyResult<Self> {
        if !alpha.is_finite()
            || !beta.is_finite()
            || alpha < 0.0
            || beta < 0.0
            || alpha + beta <= 0.0
        {
            return Err(PyValueError::new_err(
                "alpha and beta must be finite, non-negative and not both zero",
            ));
        }
        Ok(Self { k, alpha, beta })
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (py.get_type::<Tversky>(), (self.k, self.alpha, self.beta)).into_py_any(py)
    }

    fn get_k(&self) -> usize {
        self.k
    }

    fn get_profile(&self, string: &str) -> HashMap<String, usize> {
        core::shingle::profile(string, self.k)
    }

    #[getter]
    fn alpha(&self) -> f64 {
        self.alpha
    }

    #[getter]
    fn beta(&self) -> f64 {
        self.beta
    }

    fn __getattr__(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        if name == "k" {
            self.k.into_py_any(py)
        } else {
            Err(PyAttributeError::new_err(name.to_string()))
        }
    }

    fn similarity(&self, s0: &str, s1: &str) -> f64 {
        core::tversky::similarity(s0, s1, self.k, self.alpha, self.beta)
    }

    fn distance(&self, s0: &str, s1: &str) -> f64 {
        core::tversky::distance(s0, s1, self.k, self.alpha, self.beta)
    }
}

#[pyclass(module = "strsimpy.tanimoto")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tanimoto {
    k: usize,
}

#[pymethods]
impl Tanimoto {
    #[new]
    #[pyo3(signature = (k=3))]
    fn new(k: usize) -> Self {
        Self { k }
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (py.get_type::<Tanimoto>(), (self.k,)).into_py_any(py)
    }

    fn get_k(&self) -> usize {
        self.k
    }

    fn get_profile(&self, string: &str) -> HashMap<String, usize> {
        core::shingle::profile(string, self.k)
    }

    fn __getattr__(&self, py: Python<'_>, name: &str) -> PyResult<Py<PyAny>> {
        if name == "k" {
            self.k.into_py_any(py)
        } else {
            Err(PyAttributeError::new_err(name.to_string()))
        }
    }

    fn similarity(&self, s0: &str, s1: &str) -> f64 {
        core::tanimoto::similarity(s0, s1, self.k)
    }

    fn distance(&self, s0: &str, s1: &str) -> f64 {
        core::tanimoto::distance(s0, s1, self.k)
    }
}

#[pyclass(module = "strsimpy.bag")]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bag;

#[pymethods]
impl Bag {
    #[new]
    fn new() -> Self {
        Self
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (py.get_type::<Bag>(), ()).into_py_any(py)
    }

    fn distance(&self, s0: &str, s1: &str) -> usize {
        core::bag::distance(s0, s1)
    }
}

fn parse_inner(inner: &str) -> PyResult<core::monge_elkan::InnerSimilarity> {
    match inner {
        "jaro_winkler" => Ok(core::monge_elkan::InnerSimilarity::JaroWinkler),
        "normalized_levenshtein" => {
            Ok(core::monge_elkan::InnerSimilarity::NormalizedLevenshtein)
        }
        _ => Err(PyValueError::new_err(format!(
            "unknown inner similarity: {inner:?} (expected \"jaro_winkler\" or \"normalized_levenshtein\")"
        ))),
    }
}

fn inner_name(inner: core::monge_elkan::InnerSimilarity) -> &'static str {
    match inner {
        core::monge_elkan::InnerSimilarity::JaroWinkler => "jaro_winkler",
        core::monge_elkan::InnerSimilarity::NormalizedLevenshtein => "normalized_levenshtein",
    }
}

#[pyclass(module = "strsimpy.monge_elkan")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MongeElkan {
    inner: core::monge_elkan::InnerSimilarity,
    symmetric: bool,
}

#[pymethods]
impl MongeElkan {
    #[new]
    #[pyo3(signature = (symmetric=false, inner="jaro_winkler"))]
    fn new(symmetric: bool, inner: &str) -> PyResult<Self> {
        Ok(Self {
            inner: parse_inner(inner)?,
            symmetric,
        })
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (
            py.get_type::<MongeElkan>(),
            (self.symmetric, inner_name(self.inner)),
        )
            .into_py_any(py)
    }

    #[getter]
    fn inner(&self) -> &'static str {
        inner_name(self.inner)
    }

    #[getter]
    fn symmetric(&self) -> bool {
        self.symmetric
    }

    fn similarity(&self, s0: &str, s1: &str) -> f64 {
        core::monge_elkan::similarity(s0, s1, self.inner, self.symmetric)
    }

    fn distance(&self, s0: &str, s1: &str) -> f64 {
        core::monge_elkan::distance(s0, s1, self.inner, self.symmetric)
    }
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<Tversky>()?;
    module.add_class::<Tanimoto>()?;
    module.add_class::<Bag>()?;
    module.add_class::<MongeElkan>()?;
    Ok(())
}
