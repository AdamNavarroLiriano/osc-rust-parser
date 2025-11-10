#!/usr/bin/env python3

import xml.etree.ElementTree as ET
import time
import os
from typing import List, Dict, Optional, Tuple, Any
from dataclasses import dataclass

@dataclass
class FlatOsmRow:
    """Python equivalent of the Rust FlatOsmRow structure"""
    operation: str
    changeset_id: int
    element_type: str
    element_id: int
    version: int
    timestamp: Optional[str] = None
    user: Optional[str] = None
    uid: Optional[int] = None
    lat: Optional[float] = None
    lon: Optional[float] = None
    node_refs: Optional[List[int]] = None
    members: Optional[List[Tuple[str, int, str]]] = None  # (type, ref_id, role)
    tags: Optional[Dict[str, str]] = None

    def __repr__(self):
        return f"FlatOsmRow(operation='{self.operation}', changeset_id={self.changeset_id}, element_type='{self.element_type}', element_id={self.element_id})"

class PythonOSCParser:
    """Pure Python OSC parser"""
    
    def __init__(self):
        self.element_types = {"node", "way", "relation"}
        self.operations = {"create", "modify", "delete"}
    
    def parse_node(self, node_elem: ET.Element) -> Optional[Dict[str, Any]]:
        """Parse a node element"""
        if node_elem.tag != "node":
            return None
        
        # Extract attributes
        node_data = {
            'id': node_elem.get('id', ''),
            'user': node_elem.get('user', ''),
            'uid': node_elem.get('uid', ''),
            'version': node_elem.get('version', ''),
            'changeset': node_elem.get('changeset', ''),
            'timestamp': node_elem.get('timestamp', ''),
            'lat': node_elem.get('lat'),
            'lon': node_elem.get('lon'),
            'tags': {}
        }
        
        # Extract tags
        for tag_elem in node_elem.findall('tag'):
            k = tag_elem.get('k')
            v = tag_elem.get('v')
            if k and v:
                node_data['tags'][k] = v
        
        return node_data
    
    def parse_way(self, way_elem: ET.Element) -> Optional[Dict[str, Any]]:
        """Parse a way element"""
        if way_elem.tag != "way":
            return None
        
        # Extract attributes
        way_data = {
            'id': way_elem.get('id', ''),
            'user': way_elem.get('user', ''),
            'uid': way_elem.get('uid', ''),
            'version': way_elem.get('version', ''),
            'changeset': way_elem.get('changeset', ''),
            'timestamp': way_elem.get('timestamp', ''),
            'node_refs': [],
            'tags': {}
        }
        
        # Extract node references
        for nd_elem in way_elem.findall('nd'):
            ref = nd_elem.get('ref')
            if ref:
                way_data['node_refs'].append(ref)
        
        # Extract tags
        for tag_elem in way_elem.findall('tag'):
            k = tag_elem.get('k')
            v = tag_elem.get('v')
            if k and v:
                way_data['tags'][k] = v
        
        return way_data
    
    def parse_relation(self, relation_elem: ET.Element) -> Optional[Dict[str, Any]]:
        """Parse a relation element"""
        if relation_elem.tag != "relation":
            return None
        
        # Extract attributes
        relation_data = {
            'id': relation_elem.get('id', ''),
            'user': relation_elem.get('user', ''),
            'uid': relation_elem.get('uid', ''),
            'version': relation_elem.get('version', ''),
            'changeset': relation_elem.get('changeset', ''),
            'timestamp': relation_elem.get('timestamp', ''),
            'members': [],
            'tags': {}
        }
        
        # Extract members
        for member_elem in relation_elem.findall('member'):
            member_type = member_elem.get('type')
            ref = member_elem.get('ref')
            role = member_elem.get('role', '')
            if member_type and ref:
                relation_data['members'].append((member_type, ref, role))
        
        # Extract tags
        for tag_elem in relation_elem.findall('tag'):
            k = tag_elem.get('k')
            v = tag_elem.get('v')
            if k and v:
                relation_data['tags'][k] = v
        
        return relation_data
    
    def to_flat_row(self, operation: str, changeset_id: int, element_type: str, element_data: Dict[str, Any]) -> FlatOsmRow:
        """Convert parsed element data to flat row format"""
        
        # Common fields
        uid_str = element_data.get('uid')
        uid_val = None
        if uid_str and str(uid_str).isdigit():
            uid_val = int(uid_str)
        
        row = FlatOsmRow(
            operation=operation,
            changeset_id=changeset_id,
            element_type=element_type,
            element_id=int(element_data.get('id', 0)) if element_data.get('id') else 0,
            version=int(element_data.get('version', 0)) if element_data.get('version') else 0,
            timestamp=element_data.get('timestamp') if element_data.get('timestamp') else None,
            user=element_data.get('user') if element_data.get('user') else None,
            uid=uid_val
        )
        
        # Element-specific fields
        if element_type == "node":
            row.lat = float(element_data['lat']) if element_data.get('lat') else None
            row.lon = float(element_data['lon']) if element_data.get('lon') else None
        elif element_type == "way":
            if element_data.get('node_refs'):
                row.node_refs = [int(ref) for ref in element_data['node_refs'] if ref.isdigit()]
        elif element_type == "relation":
            if element_data.get('members'):
                row.members = [(m[0], int(m[1]) if m[1].isdigit() else 0, m[2]) for m in element_data['members']]
        
        # Tags
        if element_data.get('tags'):
            row.tags = element_data['tags']
        
        return row
    
    def parse_osc_file(self, file_path: str) -> List[FlatOsmRow]:
        """Parse an OSC file and return flat rows"""
        flat_rows = []
        
        # Parse XML
        tree = ET.parse(file_path)
        root = tree.getroot()
        
        # Process each operation
        for operation_elem in root:
            if operation_elem.tag not in self.operations:
                continue
            
            operation = operation_elem.tag
            
            # Process each element within the operation
            for element_elem in operation_elem:
                if element_elem.tag not in self.element_types:
                    continue
                
                element_type = element_elem.tag
                changeset_id = int(element_elem.get('changeset', 0)) if element_elem.get('changeset') else 0
                
                # Parse the element based on its type
                if element_type == "node":
                    element_data = self.parse_node(element_elem)
                elif element_type == "way":
                    element_data = self.parse_way(element_elem)
                elif element_type == "relation":
                    element_data = self.parse_relation(element_elem)
                else:
                    continue
                
                if element_data:
                    flat_row = self.to_flat_row(operation, changeset_id, element_type, element_data)
                    flat_rows.append(flat_row)
        
        return flat_rows


def main():
    file_path = "data/398.osc.xml"
    
    # Check if file exists
    if not os.path.exists(file_path):
        print(f"Error: File {file_path} not found")
        return
    
    # Get file size
    file_size = os.path.getsize(file_path)
    print(f"File: {file_path}")
    print(f"File size: {file_size:,} bytes ({file_size / 1024 / 1024:.1f} MB)")
    print()
    
    # Initialize parser
    parser = PythonOSCParser()
    
    print("Parsing OSC file with pure Python...")
    start_time = time.time()
    
    try:
        rows = parser.parse_osc_file(file_path)
    except Exception as e:
        print(f"Error parsing file: {e}")
        import traceback
        traceback.print_exc()
        return
    
    end_time = time.time()
    parsing_time = end_time - start_time
    
    print(f"Parsed {len(rows):,} rows in {parsing_time:.3f} seconds")
    print(f"Rate: {len(rows) / parsing_time:,.0f} rows/second")
    print(f"Throughput: {file_size / parsing_time / 1024 / 1024:.1f} MB/second")
    print()
    
    # Show breakdown by operation type
    operations = {}
    element_types = {}
    
    for row in rows:
        operations[row.operation] = operations.get(row.operation, 0) + 1
        element_types[row.element_type] = element_types.get(row.element_type, 0) + 1
    
    print("Operations breakdown:")
    for op, count in sorted(operations.items()):
        print(f"  {op}: {count:,} ({count/len(rows)*100:.1f}%)")
    
    print("\nElement types breakdown:")
    for elem_type, count in sorted(element_types.items()):
        print(f"  {elem_type}: {count:,} ({count/len(rows)*100:.1f}%)")
    
    print("\nFirst 10 rows:")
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


if __name__ == "__main__":
    main()