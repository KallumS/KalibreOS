//! Is this update really KalibreOS's?
//!
//! A release is a small file (release.json) and a signature over it, made
//! with a key only the maker has. The file gives the fingerprint of each part
//! of the update, so once it's proved, every byte that follows is too.
//! Nothing is unpacked before that, and an older build is never "new".

use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};
use kos_bus::{Fault, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Release {
    pub build: u64,
    /// The finished system, by its place in the Nix store.
    pub system: String,
    /// The pieces of the archive, in order.
    pub parts: Vec<Part>,
    /// A list of what else it needs, which comes from NixOS's own store.
    pub shared: Part,
    #[serde(default)]
    pub notes: String,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Part {
    pub name: String,
    pub sha256: String,
}

fn decode(what: &str, text: &str) -> Result<Vec<u8>> {
    base64::engine::general_purpose::STANDARD.decode(text.trim()).map_err(|_| Fault(format!("The {what} is damaged.")))
}

fn plain(s: &str) -> bool {
    !s.is_empty() && !s.starts_with(['.', '-']) && s.chars().all(|c| c.is_ascii_alphanumeric() || "-._+".contains(c))
}
/// One thing in the Nix store, by its whole name and nothing cleverer.
pub fn in_store(path: &str) -> bool {
    path.strip_prefix("/nix/store/").is_some_and(|p| plain(&p.replace(['?', '='], "")))
}

pub fn prove(json: &[u8], signature: &str, key: &str, installed: u64) -> Result<Release> {
    let no = || Fault("This update isn’t signed by KalibreOS’s maker, so it was left alone.".into());
    let key: [u8; 32] = decode("key for updates", key)?.try_into().map_err(|_| Fault("The key for updates is damaged.".into()))?;
    let key = VerifyingKey::from_bytes(&key).map_err(|_| Fault("The key for updates is damaged.".into()))?;
    let signature = Signature::from_slice(&decode("signature", signature)?).map_err(|_| no())?;
    key.verify_strict(json, &signature).map_err(|_| no())?;
    let r: Release = serde_json::from_slice(json)?;
    if r.build <= installed {
        return Err(Fault(format!("Build {} isn’t newer than this one, Build {installed}.", r.build)));
    }
    let store = in_store(&r.system);
    if !store || r.parts.is_empty() || !r.parts.iter().chain([&r.shared]).all(|p| plain(&p.name)) {
        return Err("This update names files it shouldn’t, so it was left alone.".into());
    }
    Ok(r)
}

pub fn fingerprint(file: &Path) -> Result<String> {
    let mut f = std::fs::File::open(file)?;
    let mut h = Sha256::new();
    let mut b = vec![0; 1 << 20];
    loop {
        match f.read(&mut b)? {
            0 => break,
            n => h.update(&b[..n]),
        }
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Has the start-up menu given up on this system? Its file's name counts the
/// tries: “+2-1” is two left after one, “+0-3” is none left.
pub fn given_up(entries: &[(String, String)], system: &str) -> bool {
    entries.iter().any(|(name, words)| {
        let left = name.trim_end_matches(".conf").rsplit_once('+').map(|(_, n)| n.split('-').next().unwrap_or(""));
        left == Some("0") && words.split_whitespace().any(|w| w.strip_prefix("init=").and_then(|w| w.strip_suffix("/init")) == Some(system))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    #[test]
    fn only_the_makers_updates_and_only_newer_ones() {
        let b64 = |b: &[u8]| base64::engine::general_purpose::STANDARD.encode(b);
        let (maker, thief) = (SigningKey::generate(&mut rand_core::OsRng), SigningKey::generate(&mut rand_core::OsRng));
        let key = b64(maker.verifying_key().as_bytes());
        let make = |system: &str, part: &str| {
            serde_json::to_vec(&Release { build: 12, system: system.into(), parts: vec![Part { name: part.into(), sha256: "00".into() }], shared: Part { name: "shared.txt".into(), sha256: "00".into() }, notes: String::new() }).unwrap()
        };
        let good = make("/nix/store/abc-kalibreos", "update-0.zst");
        let sign = |k: &SigningKey, j: &[u8]| b64(&k.sign(j).to_bytes());
        assert_eq!(prove(&good, &sign(&maker, &good), &key, 11).unwrap().build, 12);

        assert!(prove(&good, &sign(&thief, &good), &key, 11).unwrap_err().0.contains("isn’t signed"));
        let mut changed = good.clone();
        *changed.last_mut().unwrap() = b' ';
        assert!(prove(&changed, &sign(&maker, &good), &key, 11).unwrap_err().0.contains("isn’t signed"));
        assert!(prove(&good, "", &key, 11).is_err());
        // Signed, but old: nobody can push a fixed hole back in.
        assert!(prove(&good, &sign(&maker, &good), &key, 12).unwrap_err().0.contains("isn’t newer"));
        for (system, part) in [("/etc/passwd", "a"), ("/nix/store/../x", "a"), ("/nix/store/a", "../a"), ("/nix/store/a", "-o")] {
            let bad = make(system, part);
            assert!(prove(&bad, &sign(&maker, &bad), &key, 1).is_err(), "{system} {part}");
        }
    }

    #[test]
    fn a_build_is_given_up_on_after_its_last_try() {
        let entry = |name: &str, system: &str| (name.to_string(), format!("title NixOS\noptions init=/nix/store/{system}/init quiet\n"));
        let menu = [entry("nixos-aa.conf", "good"), entry("nixos-bb+0-3.conf", "bad"), entry("nixos-cc+2-1.conf", "trying")];
        assert!(given_up(&menu, "/nix/store/bad"));
        assert!(!given_up(&menu, "/nix/store/good"));
        assert!(!given_up(&menu, "/nix/store/trying"));
    }
}
