//! Persistencia local.
//!
//! El progreso vive en IndexedDB (`rexie`) y el export/import usa JSON
//! versionado. LocalStorage no se usa para el progreso.

use lectura_domain::PersistedData;
use rexie::{ObjectStore, Rexie, TransactionMode};
use wasm_bindgen::JsValue;

const DB_NAME: &str = "aprendo-a-leer";
const STORE: &str = "kv";
const KEY: &str = "progress";

async fn open() -> Result<Rexie, rexie::Error> {
    Rexie::builder(DB_NAME)
        .version(1)
        .add_object_store(ObjectStore::new(STORE))
        .build()
        .await
}

pub async fn load() -> Option<PersistedData> {
    let db = open().await.ok()?;
    let tx = db.transaction(&[STORE], TransactionMode::ReadOnly).ok()?;
    let store = tx.store(STORE).ok()?;
    let value = store.get(JsValue::from_str(KEY)).await.ok()??;
    let value = serde_wasm_bindgen::from_value::<PersistedData>(value).ok()?;
    let _ = tx.done().await;
    Some(value)
}

pub async fn save(data: &PersistedData) {
    let Ok(db) = open().await else {
        return;
    };
    let Ok(value) = serde_wasm_bindgen::to_value(data) else {
        return;
    };
    let Ok(tx) = db.transaction(&[STORE], TransactionMode::ReadWrite) else {
        return;
    };
    let Ok(store) = tx.store(STORE) else {
        return;
    };
    let _ = store.put(&value, Some(&JsValue::from_str(KEY))).await;
    let _ = tx.done().await;
}

pub async fn clear() {
    let _ = Rexie::delete(DB_NAME).await;
}

/// Pide almacenamiento persistente cuando el navegador lo permite.
pub fn request_persistent_storage() {
    let Some(win) = web_sys::window() else {
        return;
    };
    let _ = win.navigator().storage().persist();
}
