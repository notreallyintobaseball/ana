use argon2::Argon2;

/// Hashes `password` with Argon2id using `salt` as the raw salt bytes.
/// Returns the 32-byte hash as lowercase hex.
///
/// Fails when the salt is shorter than 8 bytes (Argon2 minimum).
pub fn hash_password(password: &str, salt: &str) -> Result<String, argon2::Error> {
    let mut out = [0u8; 32];
    Argon2::default().hash_password_into(password.as_bytes(), salt.as_bytes(), &mut out)?;
    Ok(out.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_input_gives_same_hash() {
        let a = hash_password("secret", "some-salt-value").unwrap();
        let b = hash_password("secret", "some-salt-value").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
        assert_ne!(a, "secret");
    }

    #[test]
    fn different_password_or_salt_gives_different_hash() {
        let base = hash_password("secret", "some-salt-value").unwrap();
        assert_ne!(base, hash_password("other", "some-salt-value").unwrap());
        assert_ne!(base, hash_password("secret", "another-salt-value").unwrap());
    }

    #[test]
    fn rejects_too_short_salt() {
        assert!(hash_password("secret", "short").is_err());
    }
}
