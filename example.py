#!/usr/bin/env python3
"""
Example usage of the osc_parser Python module
"""

import osc_parser
import time

def main():
    print("OSC Parser - Python Bindings Example")
    print("=" * 40)
    
    # Parse the OSC file
    print("Parsing OSC file: data/160.osc")
    start_time = time.time()
    
    try:
        rows = osc_parser.parse_osc_file("data/160.osc")
        parse_time = time.time() - start_time
        
        print(f"✅ Successfully parsed {len(rows):,} rows in {parse_time:.3f}s")
        print(f"📊 Processing rate: {len(rows)/parse_time:,.0f} rows/second")
        print()
        
        # Analyze the data
        operations = {}
        element_types = {}
        
        for row in rows:
            # Count operations
            operations[row.operation] = operations.get(row.operation, 0) + 1
            
            # Count element types
            element_types[row.element_type] = element_types.get(row.element_type, 0) + 1
        
        print("📈 Summary Statistics:")
        print(f"  Operations:")
        for op, count in sorted(operations.items()):
            print(f"    {op}: {count:,} ({count/len(rows)*100:.1f}%)")
        
        print(f"  Element Types:")
        for elem_type, count in sorted(element_types.items()):
            print(f"    {elem_type}: {count:,} ({count/len(rows)*100:.1f}%)")
        
        print()
        print("🔍 Sample Data (first 3 rows):")
        print("-" * 30)
        
        for i, row in enumerate(rows[:3], 1):
            print(f"Row {i}:")
            print(f"  📝 {row.operation.upper()} {row.element_type} #{row.element_id}")
            print(f"  🔄 Changeset: {row.changeset_id}")
            print(f"  👤 User: {row.user} (UID: {row.uid})")
            print(f"  📅 Time: {row.timestamp}")
            
            if row.lat is not None and row.lon is not None:
                print(f"  🌍 Location: {row.lat:.6f}, {row.lon:.6f}")
            
            if row.node_refs:
                print(f"  🔗 References {len(row.node_refs)} nodes")
            
            if row.members:
                print(f"  👥 Has {len(row.members)} members")
                
            if row.tags:
                print(f"  🏷️  Tags ({len(row.tags)}):")
                for key, value in list(row.tags.items())[:2]:
                    print(f"     {key} = {value}")
                if len(row.tags) > 2:
                    print(f"     ... and {len(row.tags) - 2} more")
            
            print()
            
    except Exception as e:
        print(f"❌ Error parsing file: {e}")
        return 1
    
    return 0

if __name__ == "__main__":
    exit(main())