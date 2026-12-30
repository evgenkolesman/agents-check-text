//! Which files are listed but never read.

/// Files whose content must not leave the machine inside a prompt.
pub(super) fn is_secret(name: &str) -> bool {
    let name = name.to_lowercase();
    let env_file = name.starts_with(".env") && !name.ends_with(".example");
    let key_file = [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore"]
        .iter()
        .any(|end| name.ends_with(end));
    let known = [
        "credentials",
        "credentials.json",
        "secrets.json",
        "secrets.yaml",
        "secrets.yml",
        ".netrc",
        ".npmrc",
    ];
    env_file
        || key_file
        || known.contains(&name.as_str())
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
}
