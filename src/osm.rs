// use chrono::{DateTime, Utc};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename = "osmChange")]
pub struct OSC {
    #[serde(rename = "modify")]
    pub modify: Option<Vec<Modify>>,
    #[serde(rename = "create")]
    pub create: Option<Vec<Create>>,
    #[serde(rename = "delete")]
    pub delete: Option<Vec<Delete>>,
}

#[derive(Debug, Deserialize)]
pub enum Operations {
    #[serde(rename = "modify")]
    Modify(Vec<Modify>),
    #[serde(rename = "create")]
    Create(Vec<Create>),
    #[serde(rename = "delete")]
    Delete(Vec<Delete>),
}

#[derive(Debug, Deserialize)]
#[serde(rename = "modify")]
pub struct Modify {
    #[serde(rename = "$value")]
    elements: Vec<Element>,
}

#[derive(Debug, Deserialize)]
#[serde(rename = "create")]
pub struct Create {
    #[serde(rename = "$value")]
    elements: Vec<Element>,
}

#[derive(Debug, Deserialize)]
#[serde(rename = "delete")]
pub struct Delete {
    #[serde(rename = "$value")]
    elements: Vec<Element>,
}

#[derive(Debug, Deserialize)]
pub enum Element {
    #[serde(rename = "node")]
    Node(Node),
    #[serde(rename = "way")]
    Way(Way),
    #[serde(rename = "relation")]
    Relation(Relation),
}

#[derive(Debug, Deserialize)]
#[serde(rename = "node")]
pub struct Node {
    #[serde(rename = "@id")]
    id: i64,
    #[serde(rename = "@version")]
    version: i32,
    #[serde(rename = "@timestamp")]
    timestamp: DateTime<Utc>,
    #[serde(rename = "@uid")]
    uid: i64,
    #[serde(rename = "@user")]
    user: String,
    #[serde(rename = "@changeset")]
    changeset: i64,
    #[serde(rename = "@lat")]
    lat: Option<f64>,
    #[serde(rename = "@lon")]
    lon: Option<f64>,
    #[serde(rename = "tag")]
    tag: Option<Vec<Tag>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename = "way")]
pub struct Way {
    #[serde(rename = "@id")]
    id: i64,
    #[serde(rename = "@version")]
    version: i32,
    #[serde(rename = "@timestamp")]
    timestamp: DateTime<Utc>,
    #[serde(rename = "@uid")]
    uid: i64,
    #[serde(rename = "@user")]
    user: String,
    #[serde(rename = "@changeset")]
    changeset: i64,
    #[serde(rename = "nd")]
    nd: Option<Vec<Nd>>,
    #[serde(rename = "tag")]
    tag: Option<Vec<Tag>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename = "relation")]
pub struct Relation {
    #[serde(rename = "@id")]
    id: i64,
    #[serde(rename = "@version")]
    version: i32,
    #[serde(rename = "@timestamp")]
    timestamp: DateTime<Utc>,
    #[serde(rename = "@uid")]
    uid: i64,
    #[serde(rename = "@user")]
    user: String,
    #[serde(rename = "@changeset")]
    changeset: i64,
    #[serde(rename = "member")]
    member: Option<Vec<Member>>,
    #[serde(rename = "tag")]
    tag: Option<Vec<Tag>>,
}

#[derive(Debug, Deserialize)]
pub struct Tag {
    #[serde(rename = "@k")]
    k: String,
    #[serde(rename = "@v")]
    v: String,
}

#[derive(Debug, Deserialize)]
pub struct Nd {
    #[serde(rename = "@ref")]
    r#ref: String,
}

#[derive(Debug, Deserialize)]
pub struct Member {
    #[serde(rename = "@type")]
    r#type: String,
    #[serde(rename = "@ref")]
    r#ref: String,
    #[serde(rename = "@role")]
    role: String,
}
