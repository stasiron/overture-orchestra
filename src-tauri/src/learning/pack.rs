//! Reads and checks the downloaded pack. It comes from the network: data, never code.

use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

use thiserror::Error;

use super::pack_types::LearningPack;
use super::pack_wizard;

pub const MAX_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum PackError {
    #[error("Cannot read the learning pack: {0}")]
    Io(#[from] std::io::Error),
    #[error("The learning pack is larger than 5 MB")]
    TooLarge,
    #[error("The learning pack is damaged: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Unsupported learning pack format (expected 1)")]
    Format,
    #[error("The learning pack repeats the concept id \"{0}\"")]
    DuplicateConcept(String),
    #[error("A reaction in the learning pack points to a missing concept \"{0}\"")]
    UnknownConcept(String),
    #[error("The learning pack pose \"{0}\" is not an SVG image")]
    Pose(&'static str),
    #[error("The learning pack repeats the place id \"{0}\"")]
    DuplicatePlace(String),
    #[error("A place in the learning pack has an empty field (\"{0}\")")]
    InvalidPlace(String),
}

/// Missing file = `Ok(None)`. The text is a warning about a part that was left out.
pub fn load_pack(path: &Path) -> Result<Option<(LearningPack, Option<String>)>, PackError> {
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(PackError::TooLarge);
    }
    parse(&bytes).map(Some)
}

fn parse(bytes: &[u8]) -> Result<(LearningPack, Option<String>), PackError> {
    // The format goes first, so a newer pack is not reported as damaged.
    let mut value: serde_json::Value = serde_json::from_slice(bytes)?;
    if value.get("format").and_then(|f| f.as_u64()) != Some(1) {
        return Err(PackError::Format);
    }
    let wizard = value.get_mut("wizard").map(serde_json::Value::take);
    let mut pack: LearningPack = serde_json::from_value(value)?;
    let mut ids = HashSet::new();
    if let Some(c) = pack.concepts.iter().find(|c| !ids.insert(c.id.as_str())) {
        return Err(PackError::DuplicateConcept(c.id.clone()));
    }
    let missing = |r: &&super::pack_types::Reaction| !ids.contains(r.concept.as_str());
    if let Some(r) = pack.reactions.iter().find(missing) {
        return Err(PackError::UnknownConcept(r.concept.clone()));
    }
    let p = &pack.buddy.poses;
    for (name, svg) in [
        ("idle", &p.idle),
        ("walk", &p.walk),
        ("talk", &p.talk),
        ("think", &p.think),
        ("sleep", &p.sleep),
    ] {
        if !svg.starts_with("<svg") {
            return Err(PackError::Pose(name));
        }
    }
    let mut place_ids = HashSet::new();
    for place in &pack.places {
        if place.id.trim().is_empty()
            || place.label.trim().is_empty()
            || place.about.trim().is_empty()
        {
            return Err(PackError::InvalidPlace(place.id.clone()));
        }
        if !place_ids.insert(place.id.as_str()) {
            return Err(PackError::DuplicatePlace(place.id.clone()));
        }
    }
    let (wizard, warning) = pack_wizard::check(wizard.unwrap_or_default());
    pack.wizard = wizard;
    Ok((pack, warning))
}
