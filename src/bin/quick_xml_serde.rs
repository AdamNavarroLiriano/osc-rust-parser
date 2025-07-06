// #[path = "../osm.rs"]
use osc_parser::osm::OSC;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let changeset = std::fs::read_to_string("../data/160.osc")?;
    // let changeset = MODIFY_XML; // For testing with the static XML string

    // println!("Changeset content:\n{}", changeset);

    let osc = quick_xml::de::from_str::<OSC>(&changeset)?;

    // println!("Parsed OSC: {:#?}", osc);
    // println!("Parsed OSC Delete len: {:#?}", osc.delete);
    println!("Parsing done!");

    let delete = match osc.delete {
        Some(delete) => delete,
        None => {
            println!("No delete operations found.");
            return Ok(());
        }
    };

    println!("Parsed OSC Delete len: {}", delete.len());

    Ok(())
}
