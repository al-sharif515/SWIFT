fn main() {
    println!("Kernel: {}", kernel().trim());
}

fn kernel() -> String {
    std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default()
}
