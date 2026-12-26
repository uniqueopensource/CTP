use ctp_core::{Engine, Envelope, Mode, Receipt, State, Store};
use wasm_bindgen::prelude::*;
fn err(_: impl std::fmt::Display) -> JsValue {
    JsValue::from_str("CTP operation rejected")
}
#[wasm_bindgen]
pub struct Session {
    engine: Engine,
    state: State,
}
#[wasm_bindgen]
impl Session {
    #[wasm_bindgen(constructor)]
    pub fn new(policy: &str, seconds: u32) -> Result<Session, JsValue> {
        let engine = Engine::new(policy).map_err(err)?;
        let state = engine.state(seconds.into());
        Ok(Session { engine, state })
    }
    pub fn transform(&mut self, x: &str, mode: &str, seconds: u32) -> Result<String, JsValue> {
        let m: Mode =
            serde_json::from_value(serde_json::Value::String(mode.into())).map_err(err)?;
        let y = self
            .engine
            .transform(x, m, &mut self.state, seconds.into())
            .map_err(err)?;
        serde_json::to_string(&y).map_err(err)
    }
    pub fn unpack(&mut self, wire: &str, seconds: u32) -> Result<String, JsValue> {
        let e = Envelope::decode(wire.as_bytes(), false).map_err(err)?;
        self.state.restore(&e, seconds.into()).map_err(err)
    }
    pub fn expand(&mut self, digest: &str, seconds: u32) -> Result<String, JsValue> {
        self.state.vault.check(seconds.into()).map_err(err)?;
        self.state.store.get(digest).map(str::to_owned).map_err(err)
    }
    pub fn unshield(&mut self, s: &str, seconds: u32) -> Result<String, JsValue> {
        self.state.vault.restore(s, seconds.into()).map_err(err)
    }
}
#[wasm_bindgen(js_name=verifyReceipt)]
pub fn verify_receipt(wire: &str, key: &str) -> bool {
    let Ok(receipt) = serde_json::from_str::<Receipt>(wire) else {
        return false;
    };
    let mut bytes = [0; 32];
    hex::decode_to_slice(key, &mut bytes).is_ok()
        && receipt.verify(Some(&bytes), None, None).is_ok()
}
