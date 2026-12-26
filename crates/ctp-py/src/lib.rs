use ctp_core::{Engine, Envelope, Mode, Receipt, State};
use pyo3::{exceptions::PyValueError, prelude::*};
fn now() -> u64 {
    time::OffsetDateTime::now_utc().unix_timestamp() as u64
}
fn err(_: impl std::fmt::Display) -> PyErr {
    PyValueError::new_err("CTP operation rejected")
}
#[pyclass]
struct Native {
    e: Engine,
    st: State,
}
#[pymethods]
impl Native {
    #[new]
    fn new(policy: &str) -> PyResult<Self> {
        let e = Engine::new(policy).map_err(err)?;
        let st = e.state(now());
        Ok(Self { e, st })
    }
    fn transform(&mut self, x: &str, mode: &str) -> PyResult<String> {
        let m: Mode =
            serde_json::from_value(serde_json::Value::String(mode.to_owned())).map_err(err)?;
        let y = self.e.transform(x, m, &mut self.st, now()).map_err(err)?;
        serde_json::to_string(&y).map_err(err)
    }
    fn unpack(&mut self, wire: &str) -> PyResult<String> {
        let y = Envelope::decode(wire.as_bytes(), false).map_err(err)?;
        self.st.restore(&y, now()).map_err(err)
    }
    fn unshield(&mut self, x: &str) -> PyResult<String> {
        self.st.vault.restore(x, now()).map_err(err)
    }
}
#[pyfunction]
fn verify_receipt(wire: &str, public_key: &str) -> bool {
    let mut pk = [0; 32];
    hex::decode_to_slice(public_key, &mut pk).is_ok()
        && serde_json::from_str::<Receipt>(wire)
            .is_ok_and(|r| r.verify(Some(&pk), None, None).is_ok())
}
#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Native>()?;
    m.add_function(wrap_pyfunction!(verify_receipt, m)?)?;
    Ok(())
}
