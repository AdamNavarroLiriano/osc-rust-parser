use roxmltree::Document;
use std::collections::HashMap;
use std::env;
use std::time::Instant;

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

#[derive(Debug, Clone)]
struct ChangesetRow {
    changeset_id: String,
    operation: String, // "create", "modify", "delete"
    element: OsmElement,
}

/// Unified flat row structure for display
#[derive(Debug, Clone)]
struct FlatOsmRow {
    // Operation metadata
    pub operation: String, // "create", "modify", "delete"
    pub changeset_id: i64, // Changeset ID as integer

    // Element metadata (common to all types)
    pub element_type: String,      // "node", "way", "relation"
    pub element_id: i64,           // Element ID as integer
    pub version: i32,              // Version number
    pub timestamp: Option<String>, // ISO 8601 timestamp
    pub user: Option<String>,      // Username
    pub uid: Option<i64>,          // User ID

    // Node-specific fields (null for ways/relations)
    pub lat: Option<f64>, // Latitude as float
    pub lon: Option<f64>, // Longitude as float

    // Way-specific fields (null for nodes/relations)
    pub node_refs: Option<Vec<i64>>, // Array of node IDs

    // Relation-specific fields (null for nodes/ways)
    pub members: Option<Vec<RelationMember>>, // Array of member objects

    // Tags (as HashMap)
    pub tags: Option<HashMap<String, String>>, // Key-value pairs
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

    let mut node_refs = Vec::new();
    let mut tags = HashMap::new();

    for child in node.children() {
        match child.tag_name().name() {
            "nd" => {
                if let Some(ref_id) = child.attribute("ref") {
                    node_refs.push(ref_id.to_string());
                }
            }
            "tag" => {
                if let (Some(k), Some(v)) = (child.attribute("k"), child.attribute("v")) {
                    tags.insert(k.to_string(), v.to_string());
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

    let mut members = Vec::new();
    let mut tags = HashMap::new();

    for child in node.children() {
        match child.tag_name().name() {
            "member" => {
                if let (Some(member_type), Some(ref_id)) =
                    (child.attribute("type"), child.attribute("ref"))
                {
                    members.push(RelationMember {
                        member_type: member_type.to_string(),
                        ref_id: ref_id.to_string(),
                        role: child.attribute("role").unwrap_or("").to_string(),
                    });
                }
            }
            "tag" => {
                if let (Some(k), Some(v)) = (child.attribute("k"), child.attribute("v")) {
                    tags.insert(k.to_string(), v.to_string());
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

/// Parses any OSM element (node, way, or relation)
fn parse_osm_element(node: roxmltree::Node) -> Option<OsmElement> {
    match node.tag_name().name() {
        "node" => parse_node(node).map(OsmElement::Node),
        "way" => parse_way(node).map(OsmElement::Way),
        "relation" => parse_relation(node).map(OsmElement::Relation),
        _ => None,
    }
}

/// Parses the entire OSC file into changeset rows
fn parse_osc_file(doc: &Document) -> Vec<ChangesetRow> {
    let mut rows = Vec::new();

    // Find all operation blocks (create, modify, delete)
    for operation_node in doc.descendants() {
        let operation = match operation_node.tag_name().name() {
            "create" | "modify" | "delete" => operation_node.tag_name().name(),
            _ => continue,
        };

        // Process each element within the operation
        for element_node in operation_node.children() {
            if ELEMENT_TYPES.contains(&element_node.tag_name().name()) {
                if let Some(element) = parse_osm_element(element_node) {
                    let changeset_id = match &element {
                        OsmElement::Node(node) => node.changeset.clone(),
                        OsmElement::Way(way) => way.changeset.clone(),
                        OsmElement::Relation(relation) => relation.changeset.clone(),
                    };

                    rows.push(ChangesetRow {
                        changeset_id,
                        operation: operation.to_string(),
                        element,
                    });
                }
            }
        }
    }

    rows
}

/// Helper function to parse string to i64
fn parse_i64(s: &str) -> i64 {
    s.parse().unwrap_or(0)
}

/// Helper function to parse string to i32
fn parse_i32(s: &str) -> i32 {
    s.parse().unwrap_or(0)
}

/// Helper function to parse string to f64
fn parse_f64(s: &str) -> f64 {
    s.parse().unwrap_or(0.0)
}

/// Helper function to convert string node refs to i64 vector
fn parse_node_refs(node_refs: &[String]) -> Vec<i64> {
    node_refs.iter().map(|s| parse_i64(s)).collect()
}

/// Converts ChangesetRow to FlatOsmRow for export
fn to_flat_row(changeset_row: &ChangesetRow) -> FlatOsmRow {
    match &changeset_row.element {
        OsmElement::Node(node) => FlatOsmRow {
            operation: changeset_row.operation.clone(),
            changeset_id: parse_i64(&changeset_row.changeset_id),
            element_type: "node".to_string(),
            element_id: parse_i64(&node.id),
            version: parse_i32(&node.version),
            timestamp: if node.timestamp.is_empty() {
                None
            } else {
                Some(node.timestamp.clone())
            },
            user: if node.user.is_empty() {
                None
            } else {
                Some(node.user.clone())
            },
            uid: if node.uid.is_empty() {
                None
            } else {
                Some(parse_i64(&node.uid))
            },
            lat: node.lat.as_ref().map(|s| parse_f64(s)),
            lon: node.lon.as_ref().map(|s| parse_f64(s)),
            node_refs: None,
            members: None,
            tags: if node.tags.is_empty() {
                None
            } else {
                Some(node.tags.clone())
            },
        },
        OsmElement::Way(way) => FlatOsmRow {
            operation: changeset_row.operation.clone(),
            changeset_id: parse_i64(&changeset_row.changeset_id),
            element_type: "way".to_string(),
            element_id: parse_i64(&way.id),
            version: parse_i32(&way.version),
            timestamp: if way.timestamp.is_empty() {
                None
            } else {
                Some(way.timestamp.clone())
            },
            user: if way.user.is_empty() {
                None
            } else {
                Some(way.user.clone())
            },
            uid: if way.uid.is_empty() {
                None
            } else {
                Some(parse_i64(&way.uid))
            },
            lat: None,
            lon: None,
            node_refs: if way.node_refs.is_empty() {
                None
            } else {
                Some(parse_node_refs(&way.node_refs))
            },
            members: None,
            tags: if way.tags.is_empty() {
                None
            } else {
                Some(way.tags.clone())
            },
        },
        OsmElement::Relation(relation) => FlatOsmRow {
            operation: changeset_row.operation.clone(),
            changeset_id: parse_i64(&changeset_row.changeset_id),
            element_type: "relation".to_string(),
            element_id: parse_i64(&relation.id),
            version: parse_i32(&relation.version),
            timestamp: if relation.timestamp.is_empty() {
                None
            } else {
                Some(relation.timestamp.clone())
            },
            user: if relation.user.is_empty() {
                None
            } else {
                Some(relation.user.clone())
            },
            uid: if relation.uid.is_empty() {
                None
            } else {
                Some(parse_i64(&relation.uid))
            },
            lat: None,
            lon: None,
            node_refs: None,
            members: if relation.members.is_empty() {
                None
            } else {
                Some(relation.members.clone())
            },
            tags: if relation.tags.is_empty() {
                None
            } else {
                Some(relation.tags.clone())
            },
        },
    }
}

/// Converts all changeset rows to flat rows
fn to_flat_rows(changeset_rows: &[ChangesetRow]) -> Vec<FlatOsmRow> {
    changeset_rows.iter().map(to_flat_row).collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <input_file.osc>", args[0]);
        eprintln!("Examples:");
        eprintln!("  {} data/160.osc", args[0]);
        eprintln!("  {} data/398.osc.xml", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    println!("Reading OSC file: {}", input_file);
    let start = Instant::now();

    let xml_data = std::fs::read_to_string(input_file)
        .expect(&format!("Failed to read XML file: {}", input_file));

    let doc = Document::parse(&xml_data).expect("Failed to parse XML");
    let changeset_rows = parse_osc_file(&doc);
    let flat_rows = to_flat_rows(&changeset_rows);
    let total_time = start.elapsed();

    println!("Parsed {} rows in {:?}", flat_rows.len(), total_time);
    println!();

    // Print first 10 rows in a readable format
    println!("First 10 rows:");
    println!("===============");
    for (i, flat_row) in flat_rows.iter().take(10).enumerate() {
        println!("Row {}: ", i + 1);
        println!("  Operation: {}", flat_row.operation);
        println!("  Changeset ID: {}", flat_row.changeset_id);
        println!("  Element Type: {}", flat_row.element_type);
        println!("  Element ID: {}", flat_row.element_id);
        println!("  Version: {}", flat_row.version);
        println!(
            "  Timestamp: {}",
            flat_row.timestamp.as_deref().unwrap_or("N/A")
        );
        println!("  User: {}", flat_row.user.as_deref().unwrap_or("N/A"));
        println!(
            "  UID: {}",
            flat_row.uid.map_or("N/A".to_string(), |u| u.to_string())
        );

        if let (Some(lat), Some(lon)) = (flat_row.lat, flat_row.lon) {
            println!("  Coordinates: {}, {}", lat, lon);
        }

        if let Some(node_refs) = &flat_row.node_refs {
            if !node_refs.is_empty() {
                println!("  Node Refs: {:?}", node_refs);
            }
        }

        if let Some(members) = &flat_row.members {
            if !members.is_empty() {
                println!("  Members: {} member(s)", members.len());
            }
        }

        if let Some(tags) = &flat_row.tags {
            if !tags.is_empty() {
                println!("  Tags: {} tag(s)", tags.len());
                for (key, value) in tags.iter().take(3) {
                    println!("    {}: {}", key, value);
                }
                if tags.len() > 3 {
                    println!("    ... and {} more tags", tags.len() - 3);
                }
            }
        }
        println!();
    }

    if flat_rows.len() > 10 {
        println!();
        println!("... and {} more rows", flat_rows.len() - 10);
    }
}
