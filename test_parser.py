#!/usr/bin/env python3

import osc_parser

def main():
    # Parse the OSC file
    print("Parsing OSC file...")
    rows = osc_parser.parse_osc_file("data/160.osc")
    
    print(f"Parsed {len(rows)} rows")
    print()
    
    # Print first 10 rows
    print("First 10 rows:")
    print("==============")
    
    for i, row in enumerate(rows[:10]):
        print(f"Row {i+1}: {row}")
        print(f"  Operation: {row.operation}")
        print(f"  Changeset ID: {row.changeset_id}")
        print(f"  Element Type: {row.element_type}")
        print(f"  Element ID: {row.element_id}")
        print(f"  Version: {row.version}")
        print(f"  Timestamp: {row.timestamp}")
        print(f"  User: {row.user}")
        print(f"  UID: {row.uid}")
        
        if row.lat is not None and row.lon is not None:
            print(f"  Coordinates: {row.lat}, {row.lon}")
        
        if row.node_refs:
            print(f"  Node Refs: {len(row.node_refs)} nodes")
        
        if row.members:
            print(f"  Members: {len(row.members)} members")
        
        if row.tags:
            print(f"  Tags: {len(row.tags)} tags")
            # Show first few tags
            for j, (key, value) in enumerate(list(row.tags.items())[:3]):
                print(f"    {key}: {value}")
            if len(row.tags) > 3:
                print(f"    ... and {len(row.tags) - 3} more tags")
        
        print()
    
    if len(rows) > 10:
        print(f"... and {len(rows) - 10} more rows")

if __name__ == "__main__":
    main()