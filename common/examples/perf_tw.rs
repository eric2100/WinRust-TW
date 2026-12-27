//! Native smoke timing only. Do not print personal file names or returned paths.
fn main() {
    for _ in 0..11 {
        for q in ["sample.txt", "winrust.exe", "readme", "文件", "報表"] {
            let now = std::time::Instant::now();
            let count = winrust_common::search::ask_all(q).len();
            println!("{} {} {}", q, count, now.elapsed().as_micros());
        }
    }
}
