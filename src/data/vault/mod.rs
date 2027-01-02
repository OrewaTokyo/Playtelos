//! Seals the data file with a key held by the operating system.
#[cfg(target_os = "android")]
mod keystore;
#[cfg(windows)]
mod dpapi;

fn run(data: &[u8], sealing: bool) -> Option<Vec<u8>> {
    #[cfg(target_os = "android")]
    return keystore::run(crate::platform::vm()?, data, sealing);
    #[cfg(windows)]
    return dpapi::run(data, sealing);
    // Other systems are for development only and have no seal.
    #[cfg(not(any(windows, target_os = "android")))]
    {
        let _ = sealing;
        Some(data.to_vec())
    }
}

pub fn seal(data: &[u8]) -> Option<Vec<u8>> { run(data, true) }
pub fn open(data: &[u8]) -> Option<Vec<u8>> { run(data, false) }
