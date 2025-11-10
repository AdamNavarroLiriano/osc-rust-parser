#!/usr/bin/env python3

import osc_parser
import time
import os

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
    
    print("Parsing OSC file...")
    start_time = time.time()
    
    try:
        rows = osc_parser.parse_osc_file(file_path)
    except Exception as e:
        print(f"Error parsing file: {e}")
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
    
    print("\nFirst 5 rows:")
    print("=============")
    for i, row in enumerate(rows[:5]):
        print(f"Row {i+1}: {row.operation} {row.element_type} {row.element_id}")
        if row.tags:
            print(f"  Tags: {len(row.tags)} tags")
            # Show first tag
            if row.tags:
                first_tag = next(iter(row.tags.items()))
                print(f"    First tag: {first_tag[0]} = {first_tag[1]}")
        print()

if __name__ == "__main__":
    main()