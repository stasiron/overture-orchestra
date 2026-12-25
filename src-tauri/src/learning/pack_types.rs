//! Shape of `learning-pack.json` (format 1). Unknown extra fields are ignored.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LearningPack {
    pub format: u32,
    pub version: String,
    pub language: String,
    pub buddy: Buddy,
    pub labels: BTreeMap<String, String>,
    pub concepts: Vec<Concept>,
    pub reactions: Vec<Reaction>,
    pub wizard: Option<Wizard>,
    #[serde(default)]
    pub places: Vec<Place>,
}

/// A place in the app that Bit can point at (contract point 9).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub id: String,
    pub label: String,
    pub about: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Buddy {
    pub id: String,
    pub name: String,
    pub poses: Poses,
}

/// SVG sources.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Poses {
    pub idle: String,
    pub walk: String,
    pub talk: String,
    pub think: String,
    pub sleep: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Topic {
    Git,
    Agents,
    Terminal,
    Technology,
    Prompts,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Concept {
    pub id: String,
    pub topic: Topic,
    pub title: String,
    pub short: String,
    pub full: String,
    pub why: String,
    pub example: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Reaction {
    pub event: String,
    pub concept: String,
    pub text: String,
    #[serde(default)]
    pub important: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Wizard {
    pub labels: BTreeMap<String, String>,
    pub kinds: Vec<Kind>,
    pub rules: Vec<Rule>,
    pub ask_first: AskFirst,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Kind {
    pub id: String,
    pub label: String,
    #[serde(rename = "match")]
    pub matches: Vec<String>,
    pub questions: Vec<Question>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub id: String,
    pub ask: String,
    pub why: String,
    pub missing: String,
    pub ask_about: String,
    pub prefix: String,
    pub options: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Rule {
    pub id: String,
    pub label: String,
    pub why: String,
    pub text: String,
    pub on: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AskFirst {
    pub label: String,
    pub why: String,
    pub text: String,
    pub on: bool,
}
