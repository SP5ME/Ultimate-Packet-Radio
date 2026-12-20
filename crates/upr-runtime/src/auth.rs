// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 UltimatePR Station contributors. Adapted for UPR Engine.
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct Auth {
    path: PathBuf,
    username: String,
    salt: String,
    password: String,
    pub force_change: bool,
    sessions: HashMap<String, Instant>,
}

impl Auth {
    #[cfg(feature = "station")]
    pub fn load_station(path: PathBuf, loopback: bool) -> Result<Self, String> {
        let mut auth = Self::load_with_initial(path, loopback.then_some("packet"))?;
        if !loopback && auth.force_change && auth.login("admin", "packet").is_some() {
            return Err(
                "Change the initial Station password on loopback before enabling network access"
                    .into(),
            );
        }
        Ok(auth)
    }

    #[cfg(any(test, not(feature = "station")))]
    pub fn load(path: PathBuf) -> Result<Self, String> {
        Self::load_with_initial(path, None)
    }

    fn load_with_initial(path: PathBuf, initial: Option<&str>) -> Result<Self, String> {
        if !path.exists() {
            let mut auth = Self {
                path,
                username: "admin".into(),
                salt: String::new(),
                password: String::new(),
                force_change: false,
                sessions: HashMap::new(),
            };
            auth.initialize(initial)?;
            return Ok(auth);
        }
        let mut values = HashMap::new();
        let text =
            String::from_utf8(crate::storage::read_secret(&path).map_err(|e| e.to_string())?)
                .map_err(|_| "Invalid operator account")?;
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                values.insert(k.trim(), v.trim().to_owned());
            }
        }
        let username = values
            .get("username")
            .cloned()
            .filter(|v| !v.is_empty())
            .ok_or("Invalid operator account")?;
        let salt = values
            .get("salt")
            .cloned()
            .ok_or("Invalid operator account")?;
        let password = values
            .get("password")
            .cloned()
            .ok_or("Invalid operator account")?;
        let mut auth = Self {
            path,
            username,
            salt,
            password,
            force_change: values.get("force_change").is_some_and(|v| v == "true"),
            sessions: HashMap::new(),
        };
        // Never allow an upgrade to expose the predecessor's public password.
        if !auth.password.starts_with("$argon2") && auth.password == digest(&auth.salt, "packet") {
            auth.initialize(None)?;
        }
        Ok(auth)
    }
    fn initialize(&mut self, password: Option<&str>) -> Result<(), String> {
        let initial = password.map(str::to_owned).map_or_else(random, Ok)?;
        self.force_change = true;
        self.set_password(&initial)?;
        crate::storage::write_secret_atomic(
            &self.path.with_extension("initial"),
            initial.as_bytes(),
        )
        .map_err(|e| e.to_string())?;
        self.persist()
    }
    fn set_password(&mut self, password: &str) -> Result<(), String> {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
        let salt = SaltString::encode_b64(&bytes).map_err(|e| e.to_string())?;
        self.password = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| e.to_string())?
            .to_string();
        self.salt = salt.to_string();
        Ok(())
    }
    fn persist(&self) -> Result<(), String> {
        let text = format!(
            "username={}\nsalt={}\npassword={}\nforce_change={}\n",
            self.username, self.salt, self.password, self.force_change
        );
        crate::storage::write_secret_atomic(&self.path, text.as_bytes()).map_err(|e| e.to_string())
    }
    pub fn login(&mut self, username: &str, password: &str) -> Option<(String, bool)> {
        if username != self.username || password.len() > 1024 {
            return None;
        }
        if self.password.starts_with("$argon2") {
            Argon2::default()
                .verify_password(
                    password.as_bytes(),
                    &PasswordHash::new(&self.password).ok()?,
                )
                .ok()?;
        } else {
            if digest(&self.salt, password) != self.password {
                return None;
            }
            let mut next = self.clone();
            next.set_password(password).ok()?;
            next.persist().ok()?;
            *self = next;
        }
        self.sessions.retain(|_, until| *until > Instant::now());
        if self.sessions.len() >= 32
            && let Some(key) = self
                .sessions
                .iter()
                .min_by_key(|(_, until)| **until)
                .map(|(key, _)| key.clone())
        {
            self.sessions.remove(&key);
        }
        let token = random().ok()?;
        self.sessions.insert(token.clone(), expiry());
        Some((token, self.force_change))
    }
    pub fn valid_session(&self, token: &str) -> bool {
        self.sessions
            .get(token)
            .is_some_and(|until| *until > Instant::now())
    }
    pub fn logout(&mut self, token: &str) {
        self.sessions.remove(token);
    }
    pub fn update(&mut self, token: &str, username: &str, password: &str) -> Result<(), String> {
        if !self.valid_session(token) {
            return Err("Unauthorized".into());
        }
        if username.trim().is_empty() || username.len() > 64 {
            return Err("Invalid login".into());
        }
        self.apply_update(username, password)?;
        // Changing the account invalidates other sessions, but the operator
        // who just completed the change must remain logged in.
        self.sessions.insert(token.to_owned(), expiry());
        Ok(())
    }
    pub fn update_without_session(&mut self, username: &str, password: &str) -> Result<(), String> {
        if username.trim().is_empty() || username.len() > 64 {
            return Err("Invalid login".into());
        }
        self.apply_update(username, password)
    }
    fn apply_update(&mut self, username: &str, password: &str) -> Result<(), String> {
        if username.contains(['=', '\n', '\r']) || !(12..=1024).contains(&password.len()) {
            return Err("Invalid username or password (12–1024 bytes required)".into());
        }
        let mut next = self.clone();
        next.username = username.trim().to_owned();
        next.set_password(password)?;
        next.force_change = false;
        next.sessions.clear();
        next.persist()?;
        if self.force_change {
            let _ = std::fs::remove_file(self.path.with_extension("initial"));
        }
        *self = next;
        Ok(())
    }
    pub fn username(&self) -> &str {
        &self.username
    }
}

pub type SharedAuth = std::sync::Arc<Mutex<Auth>>;
fn expiry() -> Instant {
    Instant::now() + Duration::from_secs(8 * 3600)
}
fn random() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
// Read-only compatibility with old operator accounts.
fn digest(salt: &str, value: &str) -> String {
    let mut h = Sha256::new();
    h.update(salt.as_bytes());
    h.update([0]);
    h.update(value.as_bytes());
    let mut bytes: [u8; 32] = h.finalize().into();
    for _ in 0..20_000 {
        let mut round = Sha256::new();
        round.update(bytes);
        round.update(salt.as_bytes());
        bytes = round.finalize().into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::Auth;
    #[test]
    fn legacy_accounts_migrate_without_reenabling_public_credentials() {
        let root = crate::test_temp_dir("account-upgrade");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("operator.account");
        let previous = |password| {
            let hash = super::digest("old-salt", password);
            std::fs::write(
                &path,
                format!("username=admin\nsalt=old-salt\npassword={hash}\nforce_change=false\n"),
            )
            .unwrap();
        };
        previous("existing private password");
        let mut auth = Auth::load(path.clone()).unwrap();
        assert!(auth.login("admin", "incorrect").is_none());
        assert!(!std::fs::read_to_string(&path).unwrap().contains("$argon2"));
        let (token, forced) = auth.login("admin", "existing private password").unwrap();
        assert!(!forced);
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("$argon2id$")
        );
        auth.sessions
            .insert(token.clone(), std::time::Instant::now());
        assert!(!auth.valid_session(&token));
        previous("packet");
        let mut auth = Auth::load(path.clone()).unwrap();
        assert!(auth.login("admin", "packet").is_none());
        let initial = std::fs::read_to_string(path.with_extension("initial")).unwrap();
        assert!(auth.login("admin", &initial).unwrap().1);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[cfg(feature = "station")]
    #[test]
    fn station_bootstraps_locally_without_resetting_existing_accounts() {
        let root = crate::test_temp_dir("station-initial-account");
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("operator.account");
        let mut auth = Auth::load_station(path.clone(), true).unwrap();
        assert!(auth.login("ADMIN", "packet").is_none());
        assert!(auth.login("admin", "PACKET").is_none());
        let (token, forced) = auth.login("admin", "packet").unwrap();
        assert!(forced);
        assert!(Auth::load_station(path.clone(), false).is_err());
        auth.update(&token, "admin", "long test password").unwrap();
        let mut reopened = Auth::load_station(path, false).unwrap();
        assert!(reopened.login("admin", "packet").is_none());
        assert!(
            reopened
                .login("admin", "long test password")
                .is_some_and(|(_, forced)| !forced)
        );
        let mut remote = Auth::load_station(root.join("remote.account"), false).unwrap();
        assert!(remote.login("admin", "packet").is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn creates_and_logs_in() {
        let path = std::path::PathBuf::from(format!("target/auth-{}.conf", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut a = Auth::load(path.clone()).unwrap();
        assert!(a.login("admin", "packet").is_none());
        let initial = std::fs::read_to_string(path.with_extension("initial")).unwrap();
        let (s, force) = a.login("admin", &initial).unwrap();
        assert!(force && a.valid_session(&s));
        assert!(a.update(&s, "operator", "x").is_err());
        a.update(&s, "operator", "long test password").unwrap();
        assert!(!path.with_extension("initial").exists());
        assert!(a.valid_session(&s));
        assert!(
            Auth::load(path.clone())
                .unwrap()
                .login("operator", "long test password")
                .is_some()
        );
        let _ = std::fs::remove_file(path);
    }
}
