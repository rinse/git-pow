#[cfg(test)]
mod tests {
    use crate::commit_object;

    const HASH_REAL_COMMIT: &str = "00000001ae5cdc2a940a0e8702a9c7a169e43b29";
    const PATH_REAL_COMMIT_OBJECT: &str = ".git/objects/00/000001ae5cdc2a940a0e8702a9c7a169e43b29";
    fn real_commit_object() -> commit_object::CommitObject {
        commit_object::CommitObject {
            object_type: "commit".to_string(),
            size: 237,
            header_lines: vec![
                "tree 15da56f7d76b4bffdf2ac52e0e681febb79c9013",
                "parent 000000098d1f7c8e019a012faf2719b9250ee7d8",
                "author rinse <rinse418@gmail.com> 1766936809 +0900",
                "committer rinse <rinse418@gmail.com> 1766937127 +0900",
            ].iter().map(|s| s.to_string()).collect(),
            message: "implement PoC\n\npow: 0000000000831985\n".to_string(),
        }
    }

    #[test]
    fn test_read() {
        let actual = commit_object::read(PATH_REAL_COMMIT_OBJECT).unwrap();
        assert_eq!(actual, vec![99, 111, 109, 109, 105, 116, 32, 50, 51, 55, 0, 116, 114, 101, 101, 32, 49, 53, 100, 97, 53, 54, 102, 55, 100, 55, 54, 98, 52, 98, 102, 102, 100, 102, 50, 97, 99, 53, 50, 101, 48, 101, 54, 56, 49, 102, 101, 98, 98, 55, 57, 99, 57, 48, 49, 51, 10, 112, 97, 114, 101, 110, 116, 32, 48, 48, 48, 48, 48, 48, 48, 57, 56, 100, 49, 102, 55, 99, 56, 101, 48, 49, 57, 97, 48, 49, 50, 102, 97, 102, 50, 55, 49, 57, 98, 57, 50, 53, 48, 101, 101, 55, 100, 56, 10, 97, 117, 116, 104, 111, 114, 32, 114, 105, 110, 115, 101, 32, 60, 114, 105, 110, 115, 101, 52, 49, 56, 64, 103, 109, 97, 105, 108, 46, 99, 111, 109, 62, 32, 49, 55, 54, 54, 57, 51, 54, 56, 48, 57, 32, 43, 48, 57, 48, 48, 10, 99, 111, 109, 109, 105, 116, 116, 101, 114, 32, 114, 105, 110, 115, 101, 32, 60, 114, 105, 110, 115, 101, 52, 49, 56, 64, 103, 109, 97, 105, 108, 46, 99, 111, 109, 62, 32, 49, 55, 54, 54, 57, 51, 55, 49, 50, 55, 32, 43, 48, 57, 48, 48, 10, 10, 105, 109, 112, 108, 101, 109, 101, 110, 116, 32, 80, 111, 67, 10, 10, 112, 111, 119, 58, 32, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 56, 51, 49, 57, 56, 53, 10]);
    }

    #[test]
    fn test_parse() {
        let data = commit_object::read(PATH_REAL_COMMIT_OBJECT).unwrap();
        let actual = commit_object::parse(&data).unwrap();
        assert_eq!(actual, real_commit_object());
    }

    #[test]
    fn test_serialize() {
        let expected = commit_object::read(PATH_REAL_COMMIT_OBJECT).unwrap();
        let actual = commit_object::serialize(&real_commit_object());
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_hash() {
        let actual = commit_object::hash::sha1(&real_commit_object());
        assert_eq!(crate::hash::format_hash(&actual), HASH_REAL_COMMIT);
    }

    #[test]
    fn test_update_pow() {
        use crate::commit_object;
        let commit_object = commit_object::CommitObject {
            object_type: "commit".to_string(),
            size: 214,
            header_lines: vec![
                "tree 15da56f7d76b4bffdf2ac52e0e681febb79c9013",
                "parent 000000098d1f7c8e019a012faf2719b9250ee7d8",
                "author rinse <rinse418@gmail.com> 1766936809 +0900",
                "committer rinse <rinse418@gmail.com> 1766937127 +0900",
            ].iter().map(|s| s.to_string()).collect(),
            message: "implement PoC\n".to_string(),
        };
        let nonce = "0000000000831985";
        let actual = commit_object::update_pow(commit_object, nonce).unwrap();
        assert_eq!(actual, real_commit_object());
    }
}
