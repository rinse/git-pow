use crate::{CommitObject, serializer, hash};

pub fn sha1(commit: &CommitObject) -> [u8; 20] {
    let serialized_data = serializer::serialize(commit);
    hash::sha1(&serialized_data)
}
