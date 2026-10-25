//! `cargo run --release -p media --example bench -- photo.jpg`
//! Prints processing time, peak memory and output sizes (plan 06 acceptance).

fn peak_rss_mb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .map(str::to_owned)
        })
        .and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok())
        .map_or(0.0, |kb| kb / 1024.0)
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: bench <image>");
    let bytes = std::fs::read(&path).unwrap();
    let start = std::time::Instant::now();
    let p = media::process(&bytes).unwrap();
    let elapsed = start.elapsed();
    println!(
        "input   {} KB, {}x{}",
        bytes.len() / 1024,
        p.width,
        p.height
    );
    for v in &p.variants {
        println!(
            "{:<6}  {}x{}  avif {} KB  webp {} KB",
            v.name,
            v.width,
            v.height,
            v.avif.len() / 1024,
            v.webp.len() / 1024
        );
    }
    println!(
        "total   {} KB  ({:.1}% of input)",
        p.total_bytes() / 1024,
        100.0 * p.total_bytes() as f64 / bytes.len() as f64
    );
    println!(
        "time    {:.2} s   peak RSS {:.0} MB",
        elapsed.as_secs_f64(),
        peak_rss_mb()
    );
    let exif = p.variants.iter().any(|v| {
        v.webp.windows(4).any(|w| w == b"EXIF") || v.avif.windows(4).any(|w| w == b"Exif")
    });
    println!("metadata in output: {exif}");
}
