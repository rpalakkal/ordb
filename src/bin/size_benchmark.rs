use ordb::ObliviousDB;
use std::fs::File;
use std::io::Write;
use std::time::Instant;

const MB: usize = 1024 * 1024;
const GB: usize = 1024 * MB;

// Test sizes in bytes
const TEST_SIZES: [(usize, &str); 4] = [
    (100 * MB, "100MB"),
    (500 * MB, "500MB"),
    (1 * GB, "1GB"),
    (5 * GB, "5GB"),
];

// Key and value sizes for entries
const KEY_SIZE: usize = 32;
const VALUE_SIZE: usize = 256;

fn main() {
    println!("ObliviousDB Size Benchmark");
    println!("==========================\n");

    let mut csv_file = File::create("size_benchmark_results.csv")
        .expect("Failed to create CSV file");

    // Write CSV header
    writeln!(csv_file, "target_data_bytes,target_data_label,actual_data_written,db_size_bytes,num_entries,overhead_ratio,elapsed_seconds")
        .expect("Failed to write CSV header");

    for (target_size, label) in TEST_SIZES.iter() {
        println!("\n--- Testing {} data write ---", label);

        let db = ObliviousDB::new();
        let entry_size = KEY_SIZE + VALUE_SIZE;
        let num_entries = target_size / entry_size;

        println!("Target: {} bytes ({} entries of {} bytes each)", target_size, num_entries, entry_size);

        let start = Instant::now();
        let mut total_data_written: usize = 0;

        // Write entries and periodically report progress
        let report_interval = std::cmp::max(1, num_entries / 10);
        for i in 0..num_entries {
            // Generate random key and value
            let key: [u8; KEY_SIZE] = rand::random();
            let value: Vec<u8> = (0..VALUE_SIZE).map(|_| rand::random::<u8>()).collect();

            db.insert(&key, &value);
            total_data_written += KEY_SIZE + VALUE_SIZE;

            // Report progress every 10%
            if i > 0 && i % report_interval == 0 {
                let progress = (i as f64 / num_entries as f64) * 100.0;
                let db_size = db.total_bytes();
                println!(
                    "  Progress: {:.0}% | Data written: {:.2} MB | DB size: {:.2} MB | Overhead: {:.2}x",
                    progress,
                    total_data_written as f64 / MB as f64,
                    db_size as f64 / MB as f64,
                    db_size as f64 / total_data_written as f64
                );
            }
        }

        let elapsed = start.elapsed();
        let db_size = db.total_bytes();
        let overhead_ratio = db_size as f64 / total_data_written as f64;

        println!("\nResults for {}:", label);
        println!("  Data written: {:.2} MB", total_data_written as f64 / MB as f64);
        println!("  DB size: {:.2} MB", db_size as f64 / MB as f64);
        println!("  Overhead ratio: {:.2}x", overhead_ratio);
        println!("  Entries stored: {}", num_entries);
        println!("  Time elapsed: {:.2}s", elapsed.as_secs_f64());
        println!("  Throughput: {:.2} entries/sec", num_entries as f64 / elapsed.as_secs_f64());

        // Print detailed meta state
        println!("\nDetailed DB state:");
        db.print_meta_state();

        // Write to CSV
        writeln!(
            csv_file,
            "{},{},{},{},{},{:.4},{:.2}",
            target_size,
            label,
            total_data_written,
            db_size,
            num_entries,
            overhead_ratio,
            elapsed.as_secs_f64()
        ).expect("Failed to write CSV row");

        csv_file.flush().expect("Failed to flush CSV");
        println!("\nResults saved to size_benchmark_results.csv");
    }

    println!("\n\n=== Benchmark Complete ===");
    println!("Results saved to: size_benchmark_results.csv");
}
