use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use hmac::Hmac;
use pbkdf2::pbkdf2;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

const EMBEDDED_BUNDLE_JSON: &str = include_str!("../activation_bundle.json");
const KEY_PAYLOAD_PREFIX: &str = "mbr-openrouter-v1:";
const PBKDF2_ITERATIONS: u32 = 210_000;
const LOCAL_CACHE_PASS: &[u8] = b"mybestreviews-local-family-cache-v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationSlot {
    pub slot_id: String,
    pub label_hint: String,
    pub salt_b64: String,
    pub nonce_b64: String,
    pub pbkdf2_iters: u32,
    pub ciphertext_b64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationBundle {
    pub version: u32,
    pub provider: String,
    pub default_model: String,
    pub slots: Vec<ActivationSlot>,
}

impl Default for ActivationBundle {
    fn default() -> Self {
        Self {
            version: 1,
            provider: "openrouter".to_string(),
            default_model: "typesafe/jev-1.14".to_string(),
            slots: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LocalStoredSecret {
    source: String, // "activation_code" | "personal_key"
    label: String,
    model: String,
    salt_b64: String,
    nonce_b64: String,
    ciphertext_b64: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ActivationStatus {
    pub unlocked: bool,
    pub source: Option<String>,
    pub label: Option<String>,
    pub model: String,
    pub available_slots_count: usize,
}

#[derive(Clone)]
pub struct ActivationManager {
    data_dir: PathBuf,
    custom_bundle_override: Option<ActivationBundle>,
    active_key: Arc<RwLock<Option<(String, String, String)>>>, // (api_key, source, label)
    active_model: Arc<RwLock<String>>,
}

/// Normalizes user-entered activation codes: trims, strips spaces/dashes/underscores, and uppercases
/// so `"nonna-bakery-2026"`, `"NONNA BAKERY 2026"`, and `"NONNA-BAKERY-2026"` all match identically.
pub fn normalize_activation_code(raw: &str) -> String {
    raw.trim()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
        .flat_map(|c| c.to_uppercase())
        .collect()
}

fn derive_aes_key(secret_bytes: &[u8], salt: &[u8], iters: u32) -> [u8; 32] {
    let mut key = [0u8; 32];
    pbkdf2::<Hmac<Sha256>>(secret_bytes, salt, iters, &mut key)
        .expect("PBKDF2-HMAC-SHA256 derivation length is valid");
    key
}

fn encrypt_with_passphrase(plaintext: &str, passphrase: &[u8], iters: u32) -> Result<(String, String, String), String> {
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let key_bytes = derive_aes_key(passphrase, &salt, iters);
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| format!("Failed to initialize AES-256-GCM: {}", e))?;
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| format!("Encryption error: {}", e))?;

    Ok((
        B64.encode(salt),
        B64.encode(nonce_bytes),
        B64.encode(ciphertext),
    ))
}

fn decrypt_with_passphrase(
    salt_b64: &str,
    nonce_b64: &str,
    ciphertext_b64: &str,
    passphrase: &[u8],
    iters: u32,
) -> Result<String, String> {
    let salt = B64
        .decode(salt_b64.trim())
        .map_err(|_| "Invalid base64 salt".to_string())?;
    let nonce_bytes = B64
        .decode(nonce_b64.trim())
        .map_err(|_| "Invalid base64 nonce".to_string())?;
    if nonce_bytes.len() != 12 {
        return Err("Invalid AES-GCM nonce length".to_string());
    }
    let ciphertext = B64
        .decode(ciphertext_b64.trim())
        .map_err(|_| "Invalid base64 ciphertext".to_string())?;

    let key_bytes = derive_aes_key(passphrase, &salt, iters);
    let cipher = Aes256Gcm::new_from_slice(&key_bytes)
        .map_err(|e| format!("Cipher init error: {}", e))?;
    let nonce = Nonce::from_slice(&nonce_bytes);

    let plain_bytes = cipher
        .decrypt(nonce, ciphertext.as_ref())
        .map_err(|_| "Decryption failed (incorrect code)".to_string())?;

    String::from_utf8(plain_bytes).map_err(|_| "Decrypted payload is not valid UTF-8".to_string())
}

/// Admin helper: creates an `ActivationBundle` encrypting one OpenRouter API key under multiple
/// family/tester activation codes (`"CODE"` or `"LABEL=CODE"`).
pub fn create_activation_bundle(
    openrouter_key: &str,
    raw_codes: &[String],
    default_model: Option<&str>,
) -> Result<ActivationBundle, String> {
    let clean_key = openrouter_key.trim();
    if clean_key.is_empty() {
        return Err("OpenRouter API key cannot be empty.".to_string());
    }
    if raw_codes.is_empty() {
        return Err("Provide at least one activation code.".to_string());
    }

    let payload = format!("{}{}", KEY_PAYLOAD_PREFIX, clean_key);
    let mut slots = Vec::with_capacity(raw_codes.len());

    for (idx, item) in raw_codes.iter().enumerate() {
        let (label_hint, code_part) = if let Some((lbl, cd)) = item.split_once('=') {
            (lbl.trim().to_string(), cd.trim().to_string())
        } else {
            (format!("Family Member #{}", idx + 1), item.trim().to_string())
        };
        let norm_code = normalize_activation_code(&code_part);
        if norm_code.len() < 4 {
            return Err(format!(
                "Activation code '{}' is too short (must have at least 4 alphanumeric characters).",
                item
            ));
        }

        let (salt_b64, nonce_b64, ciphertext_b64) =
            encrypt_with_passphrase(&payload, norm_code.as_bytes(), PBKDF2_ITERATIONS)?;

        slots.push(ActivationSlot {
            slot_id: format!("slot_{:02}", idx + 1),
            label_hint,
            salt_b64,
            nonce_b64,
            pbkdf2_iters: PBKDF2_ITERATIONS,
            ciphertext_b64,
        });
    }

    Ok(ActivationBundle {
        version: 1,
        provider: "openrouter".to_string(),
        default_model: default_model
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("typesafe/jev-1.14")
            .to_string(),
        slots,
    })
}

pub fn unlock_bundle_with_code(
    bundle: &ActivationBundle,
    entered_code: &str,
) -> Result<(String, String), String> {
    let norm = normalize_activation_code(entered_code);
    if norm.is_empty() {
        return Err("Please enter an activation code.".to_string());
    }
    if bundle.slots.is_empty() {
        return Err(
            "No activation code slots are configured in this build yet. Either generate activation_bundle.json with `mybestreviews admin create-codes` or enter your own OpenRouter API key."
                .to_string(),
        );
    }

    for slot in &bundle.slots {
        let iters = slot.pbkdf2_iters.max(10_000);
        if let Ok(decrypted) = decrypt_with_passphrase(
            &slot.salt_b64,
            &slot.nonce_b64,
            &slot.ciphertext_b64,
            norm.as_bytes(),
            iters,
        ) {
            if let Some(api_key) = decrypted.strip_prefix(KEY_PAYLOAD_PREFIX) {
                return Ok((api_key.to_string(), slot.label_hint.clone()));
            }
        }
    }

    Err("Invalid activation code. Please double-check the code and try again.".to_string())
}

impl ActivationManager {
    pub fn new(data_dir: &Path) -> Self {
        Self::new_with_bundle(data_dir, None)
    }

    pub fn new_with_bundle(data_dir: &Path, custom_bundle: Option<ActivationBundle>) -> Self {
        let mgr = Self {
            data_dir: data_dir.to_path_buf(),
            custom_bundle_override: custom_bundle,
            active_key: Arc::new(RwLock::new(None)),
            active_model: Arc::new(RwLock::new("typesafe/jev-1.14".to_string())),
        };
        mgr.try_restore_cached_key();
        mgr
    }

    fn local_cache_path(&self) -> PathBuf {
        self.data_dir.join("local_ai_key.enc")
    }

    fn external_bundle_path(&self) -> PathBuf {
        self.data_dir.join("activation_bundle.json")
    }

    pub fn load_effective_bundle(&self) -> ActivationBundle {
        if let Some(ref b) = self.custom_bundle_override {
            return b.clone();
        }
        let ext_path = self.external_bundle_path();
        if let Ok(txt) = std::fs::read_to_string(&ext_path) {
            if let Ok(b) = serde_json::from_str::<ActivationBundle>(&txt) {
                if !b.slots.is_empty() {
                    return b;
                }
            }
        }
        serde_json::from_str::<ActivationBundle>(EMBEDDED_BUNDLE_JSON).unwrap_or_default()
    }

    fn try_restore_cached_key(&self) {
        let cache_path = self.local_cache_path();
        let Ok(raw) = std::fs::read_to_string(&cache_path) else {
            return;
        };
        let Ok(stored) = serde_json::from_str::<LocalStoredSecret>(&raw) else {
            return;
        };
        if let Ok(decrypted) = decrypt_with_passphrase(
            &stored.salt_b64,
            &stored.nonce_b64,
            &stored.ciphertext_b64,
            LOCAL_CACHE_PASS,
            60_000,
        ) {
            if let Some(k) = decrypted.strip_prefix(KEY_PAYLOAD_PREFIX) {
                if !k.trim().is_empty() {
                    if let Ok(mut guard) = self.active_key.write() {
                        *guard = Some((k.to_string(), stored.source, stored.label));
                    }
                    if !stored.model.trim().is_empty() {
                        if let Ok(mut mg) = self.active_model.write() {
                            *mg = stored.model;
                        }
                    }
                }
            }
        }
    }

    fn persist_cached_key(&self, api_key: &str, source: &str, label: &str, model: &str) -> Result<(), String> {
        let _ = std::fs::create_dir_all(&self.data_dir);
        let payload = format!("{}{}", KEY_PAYLOAD_PREFIX, api_key.trim());
        let (salt_b64, nonce_b64, ciphertext_b64) =
            encrypt_with_passphrase(&payload, LOCAL_CACHE_PASS, 60_000)?;
        let stored = LocalStoredSecret {
            source: source.to_string(),
            label: label.to_string(),
            model: model.to_string(),
            salt_b64,
            nonce_b64,
            ciphertext_b64,
        };
        let json_str = serde_json::to_string_pretty(&stored)
            .map_err(|e| format!("Failed to serialize cached key: {}", e))?;
        std::fs::write(self.local_cache_path(), json_str)
            .map_err(|e| format!("Failed to write cached key: {}", e))
    }

    pub fn activate_with_code(&self, code: &str) -> Result<ActivationStatus, String> {
        let bundle = self.load_effective_bundle();
        let (api_key, slot_label) = unlock_bundle_with_code(&bundle, code)?;
        let model = bundle.default_model.clone();
        self.persist_cached_key(&api_key, "activation_code", &slot_label, &model)?;
        if let Ok(mut guard) = self.active_key.write() {
            *guard = Some((api_key, "activation_code".to_string(), slot_label));
        }
        if let Ok(mut mg) = self.active_model.write() {
            *mg = model;
        }
        Ok(self.get_status())
    }

    pub fn activate_with_personal_key(&self, api_key: &str, model: Option<&str>) -> Result<ActivationStatus, String> {
        let clean = api_key.trim();
        if clean.len() < 10 {
            return Err("Please enter a valid OpenRouter API key (e.g. sk-or-v1-...).".to_string());
        }
        let chosen_model = model
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .unwrap_or("typesafe/jev-1.14")
            .to_string();
        let label = "Personal OpenRouter Key".to_string();
        self.persist_cached_key(clean, "personal_key", &label, &chosen_model)?;
        if let Ok(mut guard) = self.active_key.write() {
            *guard = Some((clean.to_string(), "personal_key".to_string(), label));
        }
        if let Ok(mut mg) = self.active_model.write() {
            *mg = chosen_model;
        }
        Ok(self.get_status())
    }

    pub fn clear_activation(&self) -> ActivationStatus {
        let _ = std::fs::remove_file(self.local_cache_path());
        if let Ok(mut guard) = self.active_key.write() {
            *guard = None;
        }
        self.get_status()
    }

    pub fn get_api_key(&self) -> Option<String> {
        self.active_key
            .read()
            .ok()
            .and_then(|g| g.as_ref().map(|(k, _, _)| k.clone()))
    }

    pub fn get_model(&self) -> String {
        self.active_model
            .read()
            .ok()
            .map(|g| g.clone())
            .unwrap_or_else(|| "typesafe/jev-1.14".to_string())
    }

    pub fn get_status(&self) -> ActivationStatus {
        let bundle = self.load_effective_bundle();
        let model = self.get_model();
        if let Ok(guard) = self.active_key.read() {
            if let Some((_, ref src, ref lbl)) = *guard {
                return ActivationStatus {
                    unlocked: true,
                    source: Some(src.clone()),
                    label: Some(lbl.clone()),
                    model,
                    available_slots_count: bundle.slots.len(),
                };
            }
        }
        ActivationStatus {
            unlocked: false,
            source: None,
            label: None,
            model,
            available_slots_count: bundle.slots.len(),
        }
    }
}
