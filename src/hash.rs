use sha1::{Sha1, Digest};

pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut hasher = Sha1::new();
    hasher.update(data);
    let hash = hasher.finalize();
    let slice = hash.as_slice();
    assert_eq!(slice.len(), 20, "sha1 length must be 20");
    let mut array: [u8; 20] = [0; 20];
    for i in 0..20 {
        array[i] = slice[i];
    }
    array
}

pub fn format_hash(hash: &[u8]) -> String {
    hash.iter().map(|n| format!("{:02x}", n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_sha1_deterministic() {
        let data = b"test data";
        let hash1 = sha1(data);
        let hash2 = sha1(data);
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_sha1_known_value() {
        // 既知の値でテスト
        let data = b"hello world";
        let hash = sha1(data);
        // "hello world"のSHA-1ハッシュは既知の値
        assert_eq!(format_hash(&hash), "2aae6c35c94fcfb415dbe95f408b9ce91ee846ed");
    }

    #[test]
    fn test_sha1_empty_data() {
        let data = b"";
        let hash = sha1(data);
        // 空データのSHA-1ハッシュは既知の値
        assert_eq!(format_hash(&hash), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    }
}
