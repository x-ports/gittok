pub fn encode_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    for byte in key.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_') {
            out.push(byte as char);
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_keys_without_collisions() {
        assert_eq!(
            encode_key("github.com/orga/orga"),
            "github.com%2Forga%2Forga"
        );
        assert_ne!(encode_key("a/b"), encode_key("a_b"));
        assert_eq!(
            encode_key("ghe.example.com:8443/org/token"),
            "ghe.example.com%3A8443%2Forg%2Ftoken"
        );
    }
}
