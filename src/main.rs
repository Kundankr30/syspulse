mod alerts;
mod config;
mod collector;
fn main() {
    let processes =
        collector::process::collect_processes();

    println!("Found {} processes", processes.len());

    for p in processes.iter().take(10) {
        println!("{:?}", p);
    }
}
