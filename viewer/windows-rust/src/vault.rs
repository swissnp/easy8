//! Generic credentials are scoped to the current Windows user on this machine.
//! Devices are re-synced before use. Flattening keeps V3-only entries readable.
use crate::{easylive::CloudAccount, p2pa::Login};

#[derive(serde::Deserialize)]
pub struct Saved {
    #[serde(flatten)]
    pub account: CloudAccount,
    #[serde(default)]
    pub p2pa: Option<Login>,
}

#[cfg(any(windows, test))]
fn encode(account: &CloudAccount, p2pa: Option<&Login>) -> serde_json::Result<Vec<u8>> {
    #[derive(serde::Serialize)]
    struct Entry<'a> {
        #[serde(flatten)]
        account: &'a CloudAccount,
        #[serde(skip_serializing_if = "Option::is_none")]
        p2pa: Option<&'a Login>,
    }
    serde_json::to_vec(&Entry { account, p2pa })
}

#[cfg(windows)]
mod native {
    use super::*;
    use windows_sys::Win32::Security::Credentials::*;
    fn name(id: &str) -> Vec<u16> {
        format!("ChannelOne/EasyLive/{id}\0")
            .encode_utf16()
            .collect()
    }
    pub fn save(id: &str, acct: &CloudAccount, login: Option<&Login>) -> bool {
        write(id, encode(acct, login))
    }
    pub fn save_a(id: &str, login: &Login) -> bool {
        write(id, serde_json::to_vec(login))
    }
    fn write(id: &str, encoded: serde_json::Result<Vec<u8>>) -> bool {
        let Ok(mut bytes) = encoded else {
            return false;
        };
        let mut target = name(id);
        let mut user = "EasyLive\0".encode_utf16().collect::<Vec<_>>();
        // All buffers outlive the synchronous call.
        let result = unsafe {
            let mut cred: CREDENTIALW = std::mem::zeroed();
            cred.Type = CRED_TYPE_GENERIC;
            cred.TargetName = target.as_mut_ptr();
            cred.UserName = user.as_mut_ptr();
            cred.Persist = CRED_PERSIST_LOCAL_MACHINE;
            cred.CredentialBlob = bytes.as_mut_ptr();
            cred.CredentialBlobSize = bytes.len() as u32;
            CredWriteW(&cred, 0) != 0
        };
        bytes.fill(0);
        result
    }
    pub fn load(id: &str) -> Option<Saved> {
        read(id)
    }
    pub fn load_a(id: &str) -> Option<Login> {
        read(id)
    }
    fn read<T: serde::de::DeserializeOwned>(id: &str) -> Option<T> {
        let mut cred = std::ptr::null_mut();
        // CredReadW owns the returned buffers until CredFree.
        unsafe {
            if CredReadW(name(id).as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred) == 0 {
                return None;
            }
            let result = if (*cred).CredentialBlob.is_null() {
                None
            } else {
                serde_json::from_slice(std::slice::from_raw_parts(
                    (*cred).CredentialBlob,
                    (*cred).CredentialBlobSize as usize,
                ))
                .ok()
            };
            CredFree(cred.cast());
            result
        }
    }
    pub fn delete(id: &str) -> bool {
        unsafe { CredDeleteW(name(id).as_ptr(), CRED_TYPE_GENERIC, 0) != 0 }
    }
}
#[cfg(windows)]
pub use native::*;
#[cfg(not(windows))]
pub fn save(_: &str, _: &CloudAccount, _: Option<&Login>) -> bool {
    false
}
#[cfg(not(windows))]
pub fn load(_: &str) -> Option<Saved> {
    None
}
#[cfg(not(windows))]
pub fn save_a(_: &str, _: &Login) -> bool {
    false
}
#[cfg(not(windows))]
pub fn load_a(_: &str) -> Option<Login> {
    None
}
#[cfg(not(windows))]
pub fn delete(_: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_and_paired_entries_preserve_the_original_login() {
        let country = crate::easylive::load_countries()
            .into_iter()
            .find(|c| c.abbr == "TH")
            .unwrap();
        let account = CloudAccount {
            account: "Caption".into(),
            api_domain: country.api_domain.clone(),
            country,
            login_id: "login".into(),
            user_id: "user".into(),
            token: "session".into(),
            relay_web: String::new(),
            mqtt_web: String::new(),
            client_uuid: "unit".into(),
            devices: vec![],
        };
        let login = Login {
            username: "test@example.invalid".into(),
            password: "sample only ".into(),
            region: "TH".into(),
        };
        let legacy = serde_json::to_vec(&account).unwrap();
        assert!(serde_json::from_slice::<Saved>(&legacy)
            .unwrap()
            .p2pa
            .is_none());
        assert_eq!(encode(&account, None).unwrap(), legacy);
        let paired: Saved =
            serde_json::from_slice(&encode(&account, Some(&login)).unwrap()).unwrap();
        assert_eq!(paired.account.account, "Caption");
        assert!(paired.account.authenticated());
        let restored = paired.p2pa.unwrap();
        assert_eq!(restored.username, login.username);
        assert_eq!(restored.password, login.password);
        assert_eq!(restored.region, "TH");
    }
}
