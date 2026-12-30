use hondana_domain::Store;
use serde::{Deserialize, Serialize};

use crate::ImportError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalScanResult {
    pub store: Store,
    pub outcome: Result<String, String>,
}

#[derive(Serialize, Deserialize)]
struct ScanDto {
    store: String,
    payload: Option<String>,
    error: Option<String>,
}

fn store_code(store: Store) -> &'static str {
    match store {
        Store::Kindle => "kindle",
        Store::Kobo => "kobo",
    }
}

fn to_dto(result: &LocalScanResult) -> ScanDto {
    let (payload, error) = match &result.outcome {
        Ok(payload) => (Some(payload.clone()), None),
        Err(message) => (None, Some(message.clone())),
    };
    ScanDto {
        store: store_code(result.store).to_owned(),
        payload,
        error,
    }
}

fn from_dto(dto: ScanDto) -> Result<LocalScanResult, ImportError> {
    let store = Store::ALL
        .into_iter()
        .find(|s| store_code(*s) == dto.store)
        .ok_or(ImportError::UnknownStore)?;
    let outcome = match (dto.payload, dto.error) {
        (Some(payload), None) => Ok(payload),
        (None, Some(message)) => Err(message),
        (Some(_) | None, Some(_) | None) => return Err(ImportError::InvalidJson),
    };
    Ok(LocalScanResult { store, outcome })
}

pub fn scan_results_to_json(results: &[LocalScanResult]) -> String {
    serde_json::to_string(&results.iter().map(to_dto).collect::<Vec<_>>()).unwrap_or_else(|_| String::from("[]"))
}

pub fn scan_results_from_json(json: &str) -> Result<Vec<LocalScanResult>, ImportError> {
    let dtos: Vec<ScanDto> = serde_json::from_str(json).map_err(|_| ImportError::InvalidJson)?;
    dtos.into_iter().map(from_dto).collect()
}
