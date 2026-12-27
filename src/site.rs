//! site.toml: what the website is made of.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub address: String,
    pub github: String,
    pub tour: String,
    #[serde(rename = "group")]
    pub groups: Vec<Group>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub title: String,
    /// The file whose sections `pages` lists.
    pub split: Option<String>,
    /// The page of what stands above the first section of `split`.
    pub intro: Option<Intro>,
    pub pages: Vec<Entry>,
    /// Does this group take the sections that no group lists?
    #[serde(default)]
    pub rest: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intro {
    pub title: String,
    pub slug: String,
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Entry {
    Section(String),
    File { file: String, sections: Option<Vec<String>>, title: Option<String>, slug: Option<String> },
}
