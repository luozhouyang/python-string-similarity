//! Python wrappers for sequence alignment scores: Needleman-Wunsch,
//! Smith-Waterman and Gotoh.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::IntoPyObjectExt;

use strsimpy_core as core;
use strsimpy_core::alignment::AlignmentOp;

fn check_score(name: &str, value: f64) -> PyResult<()> {
    if !value.is_finite() {
        return Err(PyValueError::new_err(format!("{name} must be finite")));
    }
    Ok(())
}

fn check_gap(name: &str, value: f64) -> PyResult<()> {
    if !value.is_finite() || value < 0.0 {
        return Err(PyValueError::new_err(format!(
            "{name} must be finite and non-negative"
        )));
    }
    Ok(())
}

fn ops_to_python(s0: &str, s1: &str, ops: Vec<AlignmentOp>) -> Vec<(String, String, String)> {
    let a: Vec<char> = s0.chars().collect();
    let b: Vec<char> = s1.chars().collect();
    ops.into_iter()
        .map(|op| match op {
            AlignmentOp::Match { source, target } => (
                "match".to_string(),
                a[source].to_string(),
                b[target].to_string(),
            ),
            AlignmentOp::Substitute { source, target } => (
                "substitute".to_string(),
                a[source].to_string(),
                b[target].to_string(),
            ),
            AlignmentOp::Insert { target } => {
                ("insert".to_string(), String::new(), b[target].to_string())
            }
            AlignmentOp::Delete { source } => {
                ("delete".to_string(), a[source].to_string(), String::new())
            }
        })
        .collect()
}

#[pyclass(module = "strsimpy.needleman_wunsch")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeedlemanWunsch {
    match_score: f64,
    mismatch_score: f64,
    gap_cost: f64,
}

#[pymethods]
impl NeedlemanWunsch {
    #[new]
    #[pyo3(signature = (match_score=1.0, mismatch_score=-1.0, gap_cost=1.0))]
    fn new(match_score: f64, mismatch_score: f64, gap_cost: f64) -> PyResult<Self> {
        check_score("match_score", match_score)?;
        check_score("mismatch_score", mismatch_score)?;
        check_gap("gap_cost", gap_cost)?;
        Ok(Self {
            match_score,
            mismatch_score,
            gap_cost,
        })
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (
            py.get_type::<NeedlemanWunsch>(),
            (self.match_score, self.mismatch_score, self.gap_cost),
        )
            .into_py_any(py)
    }

    #[getter]
    fn match_score(&self) -> f64 {
        self.match_score
    }

    #[getter]
    fn mismatch_score(&self) -> f64 {
        self.mismatch_score
    }

    #[getter]
    fn gap_cost(&self) -> f64 {
        self.gap_cost
    }

    fn score(&self, s0: &str, s1: &str) -> f64 {
        core::needleman_wunsch::NeedlemanWunsch::new(
            self.match_score,
            self.mismatch_score,
            self.gap_cost,
        )
        .score(s0, s1)
    }

    fn alignment(&self, s0: &str, s1: &str) -> Vec<(String, String, String)> {
        let result = core::needleman_wunsch::NeedlemanWunsch::new(
            self.match_score,
            self.mismatch_score,
            self.gap_cost,
        )
        .alignment(s0, s1);
        ops_to_python(s0, s1, result.ops)
    }
}

#[pyclass(module = "strsimpy.smith_waterman")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmithWaterman {
    match_score: f64,
    mismatch_score: f64,
    gap_cost: f64,
}

#[pymethods]
impl SmithWaterman {
    #[new]
    #[pyo3(signature = (match_score=1.0, mismatch_score=-1.0, gap_cost=1.0))]
    fn new(match_score: f64, mismatch_score: f64, gap_cost: f64) -> PyResult<Self> {
        check_score("match_score", match_score)?;
        check_score("mismatch_score", mismatch_score)?;
        check_gap("gap_cost", gap_cost)?;
        Ok(Self {
            match_score,
            mismatch_score,
            gap_cost,
        })
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (
            py.get_type::<SmithWaterman>(),
            (self.match_score, self.mismatch_score, self.gap_cost),
        )
            .into_py_any(py)
    }

    #[getter]
    fn match_score(&self) -> f64 {
        self.match_score
    }

    #[getter]
    fn mismatch_score(&self) -> f64 {
        self.mismatch_score
    }

    #[getter]
    fn gap_cost(&self) -> f64 {
        self.gap_cost
    }

    fn score(&self, s0: &str, s1: &str) -> f64 {
        core::smith_waterman::SmithWaterman::new(
            self.match_score,
            self.mismatch_score,
            self.gap_cost,
        )
        .score(s0, s1)
    }

    fn alignment(&self, s0: &str, s1: &str) -> Vec<(String, String, String)> {
        let result = core::smith_waterman::SmithWaterman::new(
            self.match_score,
            self.mismatch_score,
            self.gap_cost,
        )
        .alignment(s0, s1);
        ops_to_python(s0, s1, result.ops)
    }
}

#[pyclass(module = "strsimpy.gotoh")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gotoh {
    match_score: f64,
    mismatch_score: f64,
    gap_open: f64,
    gap_extend: f64,
}

#[pymethods]
impl Gotoh {
    #[new]
    #[pyo3(signature = (match_score=1.0, mismatch_score=-1.0, gap_open=1.0, gap_extend=0.5))]
    fn new(
        match_score: f64,
        mismatch_score: f64,
        gap_open: f64,
        gap_extend: f64,
    ) -> PyResult<Self> {
        check_score("match_score", match_score)?;
        check_score("mismatch_score", mismatch_score)?;
        check_gap("gap_open", gap_open)?;
        check_gap("gap_extend", gap_extend)?;
        Ok(Self {
            match_score,
            mismatch_score,
            gap_open,
            gap_extend,
        })
    }

    fn __reduce__(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        (
            py.get_type::<Gotoh>(),
            (
                self.match_score,
                self.mismatch_score,
                self.gap_open,
                self.gap_extend,
            ),
        )
            .into_py_any(py)
    }

    #[getter]
    fn match_score(&self) -> f64 {
        self.match_score
    }

    #[getter]
    fn mismatch_score(&self) -> f64 {
        self.mismatch_score
    }

    #[getter]
    fn gap_open(&self) -> f64 {
        self.gap_open
    }

    #[getter]
    fn gap_extend(&self) -> f64 {
        self.gap_extend
    }

    fn score(&self, s0: &str, s1: &str) -> f64 {
        core::gotoh::Gotoh::new(
            self.match_score,
            self.mismatch_score,
            self.gap_open,
            self.gap_extend,
        )
        .score(s0, s1)
    }

    fn alignment(&self, s0: &str, s1: &str) -> Vec<(String, String, String)> {
        let result = core::gotoh::Gotoh::new(
            self.match_score,
            self.mismatch_score,
            self.gap_open,
            self.gap_extend,
        )
        .alignment(s0, s1);
        ops_to_python(s0, s1, result.ops)
    }
}

pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<NeedlemanWunsch>()?;
    module.add_class::<SmithWaterman>()?;
    module.add_class::<Gotoh>()?;
    Ok(())
}
