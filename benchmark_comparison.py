#!/usr/bin/env python3

import time
import os
from python_osc_parser import PythonOSCParser

def benchmark_rust_version():
    """Benchmark the Rust version"""
    print("=== Rust + PyO3 Version ===")
    try:
        import osc_parser
        
        file_path = "data/398.osc.xml"
        start_time = time.time()
        rows = osc_parser.parse_osc_file(file_path)
        end_time = time.time()
        
        parsing_time = end_time - start_time
        file_size = os.path.getsize(file_path)
        
        print(f"Parsed {len(rows):,} rows in {parsing_time:.3f} seconds")
        print(f"Rate: {len(rows) / parsing_time:,.0f} rows/second")
        print(f"Throughput: {file_size / parsing_time / 1024 / 1024:.1f} MB/second")
        
        return len(rows), parsing_time, file_size
        
    except ImportError:
        print("Rust version not available (osc_parser module not found)")
        return None, None, None

def benchmark_python_version():
    """Benchmark the pure Python version"""
    print("\n=== Pure Python Version ===")
    
    parser = PythonOSCParser()
    file_path = "data/398.osc.xml"
    
    start_time = time.time()
    rows = parser.parse_osc_file(file_path)
    end_time = time.time()
    
    parsing_time = end_time - start_time
    file_size = os.path.getsize(file_path)
    
    print(f"Parsed {len(rows):,} rows in {parsing_time:.3f} seconds")
    print(f"Rate: {len(rows) / parsing_time:,.0f} rows/second")
    print(f"Throughput: {file_size / parsing_time / 1024 / 1024:.1f} MB/second")
    
    return len(rows), parsing_time, file_size

def main():
    file_path = "data/398.osc.xml"
    
    if not os.path.exists(file_path):
        print(f"Error: File {file_path} not found")
        return
    
    file_size = os.path.getsize(file_path)
    print(f"File: {file_path}")
    print(f"File size: {file_size:,} bytes ({file_size / 1024 / 1024:.1f} MB)")
    print(f"{'='*50}")
    
    # Benchmark Rust version
    rust_rows, rust_time, _ = benchmark_rust_version()
    
    # Benchmark Python version
    python_rows, python_time, _ = benchmark_python_version()
    
    # Comparison
    if rust_time and python_time:
        print(f"\n{'='*50}")
        print("=== Performance Comparison ===")
        speedup = python_time / rust_time
        print(f"Rust is {speedup:.1f}x faster than Python")
        print(f"Rust throughput: {file_size / rust_time / 1024 / 1024:.1f} MB/s")
        print(f"Python throughput: {file_size / python_time / 1024 / 1024:.1f} MB/s")
        print(f"Throughput improvement: {(rust_time/python_time)*100:.1f}% of Python's time")
        
        if rust_rows == python_rows:
            print(f"✓ Both parsers produced the same number of rows: {rust_rows:,}")
        else:
            print(f"⚠ Row count mismatch: Rust={rust_rows:,}, Python={python_rows:,}")

if __name__ == "__main__":
    main()