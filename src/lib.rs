use pyo3::prelude::*;
use roxmltree::Document;
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Node {
    id: String,
    user: String,
    uid: String,
    version: String,
    changeset: String,
    timestamp: String,
    lat: Option<String>,
    lon: Option<String>,
    tags: HashMap<String, String>,
}

#[derive(Debug, Clone)]
struct Way {
    id: String,
    user: String,
    uid: String,
    version: String,
    changeset: String,
    timestamp: String,
    node_refs: Vec<String>,
    tags: HashMap<String, String>,
}

#[derive(Debug, Clone)]
struct RelationMember {
    member_type: String, // "node", "way", or "relation"
    ref_id: String,
    role: String,
}

#[derive(Debug, Clone)]
struct Relation {
    id: String,
    user: String,
    uid: String,
    version: String,
    changeset: String,
    timestamp: String,
    members: Vec<RelationMember>,
    tags: HashMap<String, String>,
}

#[derive(Debug, Clone)]
enum OsmElement {
    Node(Node),
    Way(Way),
    Relation(Relation),
}

/// Python-friendly flat row structure
#[pyclass]
#[derive(Debug, Clone)]
pub struct FlatOsmRow {
    #[pyo3(get)]
    pub operation: String,
    #[pyo3(get)]
    pub changeset_id: i64,
    #[pyo3(get)]
    pub element_type: String,
    #[pyo3(get)]
    pub element_id: i64,
    #[pyo3(get)]
    pub version: i32,
    #[pyo3(get)]
    pub timestamp: Option<String>,
    #[pyo3(get)]
    pub user: Option<String>,
    #[pyo3(get)]
    pub uid: Option<i64>,
    #[pyo3(get)]
    pub lat: Option<f64>,
    #[pyo3(get)]
    pub lon: Option<f64>,
    #[pyo3(get)]
    pub node_refs: Option<Vec<i64>>,
    #[pyo3(get)]
    pub members: Option<Vec<(String, i64, String)>>, // (type, ref_id, role)
    #[pyo3(get)]
    pub tags: Option<HashMap<String, String>>,
}

#[pymethods]
impl FlatOsmRow {
    fn __repr__(&self) -> String {
        format!(
            "FlatOsmRow(operation='{}', changeset_id={}, element_type='{}', element_id={})",
            self.operation, self.changeset_id, self.element_type, self.element_id
        )
    }

    fn __str__(&self) -> String {
        self.__repr__()
    }
}

const ELEMENT_TYPES: [&str; 3] = ["node", "way", "relation"];

/// Parses a node element from XML
fn parse_node(node: roxmltree::Node) -> Option<Node> {
    if node.tag_name().name() != "node" {
        return None;
    }

    let mut tags = HashMap::new();
    for child in node.children() {
        if child.tag_name().name() == "tag" {
            if let (Some(k), Some(v)) = (child.attribute("k"), child.attribute("v")) {
                tags.insert(k.to_string(), v.to_string());
            }
        }
    }

    Some(Node {
        id: node.attribute("id")?.to_string(),
        user: node.attribute("user").unwrap_or("").to_string(),
        uid: node.attribute("uid").unwrap_or("").to_string(),
        version: node.attribute("version").unwrap_or("").to_string(),
        changeset: node.attribute("changeset").unwrap_or("").to_string(),
        timestamp: node.attribute("timestamp").unwrap_or("").to_string(),
        lat: node.attribute("lat").map(|s| s.to_string()),
        lon: node.attribute("lon").map(|s| s.to_string()),
        tags,
    })
}

/// Parses a way element from XML
fn parse_way(node: roxmltree::Node) -> Option<Way> {
    if node.tag_name().name() != "way" {
        return None;
    }

    let mut tags = HashMap::new();
    let mut node_refs = Vec::new();

    for child in node.children() {
        match child.tag_name().name() {
            "tag" => {
                if let (Some(k), Some(v)) = (child.attribute("k"), child.attribute("v")) {
                    tags.insert(k.to_string(), v.to_string());
                }
            }
            "nd" => {
                if let Some(ref_id) = child.attribute("ref") {
                    node_refs.push(ref_id.to_string());
                }
            }
            _ => {}
        }
    }

    Some(Way {
        id: node.attribute("id")?.to_string(),
        user: node.attribute("user").unwrap_or("").to_string(),
        uid: node.attribute("uid").unwrap_or("").to_string(),
        version: node.attribute("version").unwrap_or("").to_string(),
        changeset: node.attribute("changeset").unwrap_or("").to_string(),
        timestamp: node.attribute("timestamp").unwrap_or("").to_string(),
        node_refs,
        tags,
    })
}

/// Parses a relation element from XML
fn parse_relation(node: roxmltree::Node) -> Option<Relation> {
    if node.tag_name().name() != "relation" {
        return None;
    }

    let mut tags = HashMap::new();
    let mut members = Vec::new();

    for child in node.children() {
        match child.tag_name().name() {
            "tag" => {
                if let (Some(k), Some(v)) = (child.attribute("k"), child.attribute("v")) {
                    tags.insert(k.to_string(), v.to_string());
                }
            }
            "member" => {
                if let (Some(member_type), Some(ref_id)) =
                    (child.attribute("type"), child.attribute("ref"))
                {
                    let role = child.attribute("role").unwrap_or("").to_string();
                    members.push(RelationMember {
                        member_type: member_type.to_string(),
                        ref_id: ref_id.to_string(),
                        role,
                    });
                }
            }
            _ => {}
        }
    }

    Some(Relation {
        id: node.attribute("id")?.to_string(),
        user: node.attribute("user").unwrap_or("").to_string(),
        uid: node.attribute("uid").unwrap_or("").to_string(),
        version: node.attribute("version").unwrap_or("").to_string(),
        changeset: node.attribute("changeset").unwrap_or("").to_string(),
        timestamp: node.attribute("timestamp").unwrap_or("").to_string(),
        members,
        tags,
    })
}

/// Converts parsed elements to flat rows
fn to_flat_row(operation: &str, changeset_id: i64, element: OsmElement) -> FlatOsmRow {
    match element {
        OsmElement::Node(node) => FlatOsmRow {
            operation: operation.to_string(),
            changeset_id,
            element_type: "node".to_string(),
            element_id: node.id.parse().unwrap_or(0),
            version: node.version.parse().unwrap_or(0),
            timestamp: if node.timestamp.is_empty() {
                None
            } else {
                Some(node.timestamp)
            },
            user: if node.user.is_empty() {
                None
            } else {
                Some(node.user)
            },
            uid: if node.uid.is_empty() {
                None
            } else {
                node.uid.parse().ok()
            },
            lat: node.lat.and_then(|s| s.parse().ok()),
            lon: node.lon.and_then(|s| s.parse().ok()),
            node_refs: None,
            members: None,
            tags: if node.tags.is_empty() {
                None
            } else {
                Some(node.tags)
            },
        },
        OsmElement::Way(way) => FlatOsmRow {
            operation: operation.to_string(),
            changeset_id,
            element_type: "way".to_string(),
            element_id: way.id.parse().unwrap_or(0),
            version: way.version.parse().unwrap_or(0),
            timestamp: if way.timestamp.is_empty() {
                None
            } else {
                Some(way.timestamp)
            },
            user: if way.user.is_empty() {
                None
            } else {
                Some(way.user)
            },
            uid: if way.uid.is_empty() {
                None
            } else {
                way.uid.parse().ok()
            },
            lat: None,
            lon: None,
            node_refs: if way.node_refs.is_empty() {
                None
            } else {
                Some(
                    way.node_refs
                        .iter()
                        .filter_map(|s| s.parse().ok())
                        .collect(),
                )
            },
            members: None,
            tags: if way.tags.is_empty() {
                None
            } else {
                Some(way.tags)
            },
        },
        OsmElement::Relation(relation) => FlatOsmRow {
            operation: operation.to_string(),
            changeset_id,
            element_type: "relation".to_string(),
            element_id: relation.id.parse().unwrap_or(0),
            version: relation.version.parse().unwrap_or(0),
            timestamp: if relation.timestamp.is_empty() {
                None
            } else {
                Some(relation.timestamp)
            },
            user: if relation.user.is_empty() {
                None
            } else {
                Some(relation.user)
            },
            uid: if relation.uid.is_empty() {
                None
            } else {
                relation.uid.parse().ok()
            },
            lat: None,
            lon: None,
            node_refs: None,
            members: if relation.members.is_empty() {
                None
            } else {
                Some(
                    relation
                        .members
                        .iter()
                        .filter_map(|m| {
                            m.ref_id
                                .parse()
                                .ok()
                                .map(|id| (m.member_type.clone(), id, m.role.clone()))
                        })
                        .collect(),
                )
            },
            tags: if relation.tags.is_empty() {
                None
            } else {
                Some(relation.tags)
            },
        },
    }
}

/// Main parser function exposed to Python
#[pyfunction]
pub fn parse_osc_file(file_path: &str) -> PyResult<Vec<FlatOsmRow>> {
    let content = std::fs::read_to_string(file_path)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyIOError, _>(e.to_string()))?;

    let doc = Document::parse(&content)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;

    let root = doc.root_element();
    let mut flat_rows = Vec::new();

    // Parse each operation (create, modify, delete)
    for operation_node in root.children() {
        if !operation_node.is_element() {
            continue;
        }

        let operation = operation_node.tag_name().name();
        if !["create", "modify", "delete"].contains(&operation) {
            continue;
        }

        // Parse each element within the operation
        for element_node in operation_node.children() {
            if !element_node.is_element() {
                continue;
            }

            let element_type = element_node.tag_name().name();
            if !ELEMENT_TYPES.contains(&element_type) {
                continue;
            }

            let changeset_id = element_node
                .attribute("changeset")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);

            let parsed_element = match element_type {
                "node" => parse_node(element_node).map(OsmElement::Node),
                "way" => parse_way(element_node).map(OsmElement::Way),
                "relation" => parse_relation(element_node).map(OsmElement::Relation),
                _ => None,
            };

            if let Some(element) = parsed_element {
                let flat_row = to_flat_row(operation, changeset_id, element);
                flat_rows.push(flat_row);
            }
        }
    }

    Ok(flat_rows)
}

/// A Python module implemented in Rust.
#[pymodule]
fn osc_parser(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_osc_file, m)?)?;
    m.add_class::<FlatOsmRow>()?;
    Ok(())
}
