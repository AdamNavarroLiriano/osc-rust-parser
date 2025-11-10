# OSC Parser

A fast OSC (OpenStreetMap Change) file parser written in Rust with Python bindings.

## Installation

```bash
pip install maturin
maturin develop
```

## Usage

```python
import osc_parser

# Parse an OSC file
rows = osc_parser.parse_osc_file("data/160.osc")

# Print first 10 rows
for i, row in enumerate(rows[:10]):
    print(f"Row {i+1}: {row}")
    print(f"  Operation: {row.operation}")
    print(f"  Changeset ID: {row.changeset_id}")
    print(f"  Element Type: {row.element_type}")
    print(f"  Element ID: {row.element_id}")
    if row.tags:
        print(f"  Tags: {len(row.tags)} tags")
    print()
```