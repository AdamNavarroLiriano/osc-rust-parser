#!/usr/bin/env python3
"""
Performance benchmark for the OSC parser
"""

import osc_parser
import time
import gc

def benchmark(filename, iterations=3):
    print(f"🚀 Benchmarking OSC Parser with {filename}")
    print(f"Running {iterations} iterations...")
    print()
    
    times = []
    row_counts = []
    
    for i in range(iterations):
        print(f"Iteration {i+1}/{iterations}...")
        
        # Force garbage collection before each run
        gc.collect()
        
        start_time = time.time()
        rows = osc_parser.parse_osc_file(filename)
        end_time = time.time()
        
        elapsed = end_time - start_time
        times.append(elapsed)
        row_counts.append(len(rows))
        
        print(f"  Parsed {len(rows):,} rows in {elapsed:.3f}s ({len(rows)/elapsed:,.0f} rows/sec)")
    
    # Calculate statistics
    avg_time = sum(times) / len(times)
    min_time = min(times)
    max_time = max(times)
    avg_rows = sum(row_counts) / len(row_counts)
    avg_rate = avg_rows / avg_time
    
    print()
    print("📊 Results:")
    print(f"  Average time: {avg_time:.3f}s")
    print(f"  Min time: {min_time:.3f}s")
    print(f"  Max time: {max_time:.3f}s")
    print(f"  Average rows: {avg_rows:,.0f}")
    print(f"  Average rate: {avg_rate:,.0f} rows/second")
    
    # Compare with theoretical speeds
    print()
    print("🔍 Performance Analysis:")
    if avg_rate > 100000:
        print("  ✅ Excellent performance (>100k rows/sec)")
    elif avg_rate > 50000:
        print("  ✅ Good performance (>50k rows/sec)")
    elif avg_rate > 10000:
        print("  ⚠️  Moderate performance (>10k rows/sec)")
    else:
        print("  ❌ Needs optimization (<10k rows/sec)")

def main():
    print("OSC Parser - Performance Benchmark")
    print("=" * 40)
    
    try:
        benchmark("data/160.osc", iterations=5)
    except FileNotFoundError:
        print("❌ Error: Could not find data/160.osc")
        print("Make sure you're running this from the project root directory.")
        return 1
    except Exception as e:
        print(f"❌ Error: {e}")
        return 1
    
    return 0

if __name__ == "__main__":
    exit(main())