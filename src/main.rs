use sysinfo::System;
use std::{thread, time::Duration};
fn main() {
let mut system =System::new_all();
loop {
system.refresh_all();
for processor in system.cpus() {
println!("{}%", processor.cpu_usage());
}
println!("RAM used: {}gb / total: {} gb", system.used_memory() /1073741824, system.total_memory() /1073741824);
thread::sleep(Duration::from_secs(60));
}
}