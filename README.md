# OSC Parser

A fast OSC (OpenStreetMap Change) file parser written in Rust with Python bindings.

This library provides high-performance parsing of OSC (OpenStreetMap Change) files, which contain sequences of create, modify, and delete operations for OpenStreetMap elements (nodes, ways, and relations).

## Features

- **Fast**: Written in Rust for maximum performance (~400k rows/second, 100 MB/second throughput)
- **Memory efficient**: Streaming parser that doesn't load the entire file into memory
- **Python friendly**: Easy-to-use Python bindings
- **Complete**: Parses all OSC elements (nodes, ways, relations) with full metadata
- **Type safe**: Strongly typed output with proper data validation

## Installation

### From PyPI (when published)
```bash
pip install osc-parser
```

### From source
```bash
git clone https://github.com/yourusername/osc-parser
cd osc-parser
pip install maturin
maturin develop --release
```

## Usage

### Basic Usage

```python
import osc_parser

# Parse an OSC file
rows = osc_parser.parse_osc_file("changeset.osc")

print(f"Parsed {len(rows)} operations")

# Access parsed data
for row in rows[:5]:  # First 5 rows
    print(f"{row.operation} {row.element_type} {row.element_id}")
    print(f"  Changeset: {row.changeset_id}")
    print(f"  Version: {row.version}")
    print(f"  User: {row.user}")
    
    # Node-specific data
    if row.element_type == "node" and row.lat and row.lon:
        print(f"  Location: {row.lat}, {row.lon}")
    
    # Way-specific data
    if row.element_type == "way" and row.node_refs:
        print(f"  Node refs: {len(row.node_refs)} nodes")
    
    # Relation-specific data
    if row.element_type == "relation" and row.members:
        print(f"  Members: {len(row.members)} members")
    
    # Tags
    if row.tags:
        print(f"  Tags: {len(row.tags)} tags")
        for key, value in list(row.tags.items())[:3]:
            print(f"    {key} = {value}")
    print()
```

### Data Structure

Each parsed row contains:

- `operation`: Operation type ("create", "modify", "delete")
- `changeset_id`: Changeset ID (integer)
- `element_type`: Element type ("node", "way", "relation")
- `element_id`: Element ID (integer)
- `version`: Version number (integer)
- `timestamp`: ISO timestamp (string, optional)
- `user`: Username (string, optional)
- `uid`: User ID (integer, optional)
- `lat`: Latitude (float, nodes only)
- `lon`: Longitude (float, nodes only)
- `node_refs`: List of node IDs (integers, ways only)
- `members`: List of (type, ref_id, role) tuples (relations only)
- `tags`: Dictionary of key-value pairs (optional)

## Performance

Benchmarked on a 880MB OSC file with 3.5M operations:
- **Parsing time**: 8.8 seconds
- **Throughput**: 99.8 MB/second
- **Rate**: 396,476 operations/second

## Pure Python Alternative

For environments where Rust extensions aren't available, a pure Python implementation is also provided:

```python
from python_osc_parser import parse_osc_file

# Same API, pure Python implementation
rows = parse_osc_file("changeset.osc")
```

Note: The pure Python version is ~10x slower but has the same output format.

## Development

### Building from source

1. Install Rust: https://rustup.rs/
2. Install Python dependencies:
   ```bash
   pip install maturin
   ```
3. Build:
   ```bash
   maturin develop --release
   ```

### Testing

```bash
python -m pytest tests/
```

## License

MIT License - see LICENSE file for details.

## Contributing

Contributions welcome! Please see CONTRIBUTING.md for guidelines.