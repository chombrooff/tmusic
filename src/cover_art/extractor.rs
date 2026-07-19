use std::path::Path;

pub fn extract_id3_picture(path: &Path) -> Option<(Vec<u8>, String)> {
    let tag = id3::Tag::read_from_path(path).ok()?;
    let picture = tag.pictures().next()?.clone();
    Some((picture.data.clone(), picture.mime_type.clone()))
}

pub fn extract_flac_picture(path: &Path) -> Option<(Vec<u8>, String)> {
    let tag = metaflac::Tag::read_from_path(path).ok()?;
    let picture = tag.pictures().next()?.clone();
    let mime = if picture.mime_type.is_empty() { "image/jpeg" } else { &picture.mime_type };
    Some((picture.data.to_vec(), mime.to_string()))
}
