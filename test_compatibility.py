#!/usr/bin/env python3

import os
from python_osc_parser import PythonOSCParser

def test_compatibility():
    """Test that both implementations produce compatible output"""
    
    # Use smaller file for testing
    file_path = "data/160.osc"
    
    if not os.path.exists(file_path):
        print(f"Error: File {file_path} not found")
        return
    
    print(f"Testing compatibility with {file_path}")
    print("="*50)
    
    # Test Python version
    print("Python implementation:")
    parser = PythonOSCParser()
    python_rows = parser.parse_osc_file(file_path)
    
    print(f"Parsed {len(python_rows)} rows")
    if python_rows:
        first_row = python_rows[0]
        print(f"First row: {first_row}")
        print(f"  Attributes: operation={first_row.operation}, changeset_id={first_row.changeset_id}")
        print(f"  Element: {first_row.element_type} {first_row.element_id}")
        print(f"  Metadata: version={first_row.version}, user={first_row.user}")
        if first_row.lat and first_row.lon:
            print(f"  Coordinates: {first_row.lat}, {first_row.lon}")
        if first_row.tags:
            print(f"  Tags: {len(first_row.tags)} tags")
    
    print()
    
    # Test Rust version if available
    try:
        import osc_parser
        print("Rust implementation:")
        rust_rows = osc_parser.parse_osc_file(file_path)
        
        print(f"Parsed {len(rust_rows)} rows")
        if rust_rows:
            first_row = rust_rows[0]
            print(f"First row: {first_row}")
            print(f"  Attributes: operation={first_row.operation}, changeset_id={first_row.changeset_id}")
            print(f"  Element: {first_row.element_type} {first_row.element_id}")
            print(f"  Metadata: version={first_row.version}, user={first_row.user}")
            if first_row.lat and first_row.lon:
                print(f"  Coordinates: {first_row.lat}, {first_row.lon}")
            if first_row.tags:
                print(f"  Tags: {len(first_row.tags)} tags")
        
        # Compare results
        print(f"\nCompatibility check:")
        if len(python_rows) == len(rust_rows):
            print(f"✓ Same number of rows: {len(python_rows)}")
        else:
            print(f"✗ Different row counts: Python={len(python_rows)}, Rust={len(rust_rows)}")
        
        # Compare first few rows
        matches = 0
        for i in range(min(10, len(python_rows), len(rust_rows))):
            py_row = python_rows[i]
            rust_row = rust_rows[i]
            
            if (py_row.operation == rust_row.operation and 
                py_row.changeset_id == rust_row.changeset_id and
                py_row.element_type == rust_row.element_type and
                py_row.element_id == rust_row.element_id):
                matches += 1
        
        print(f"✓ First 10 rows match: {matches}/10")
        
    except ImportError:
        print("Rust implementation not available for comparison")

if __name__ == "__main__":
    test_compatibility()