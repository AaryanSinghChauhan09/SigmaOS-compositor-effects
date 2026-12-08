#![forbid(unsafe_code)]
fn main() {
    let running = compositor_effects::detect_running();
    let act: Vec<_> = running.iter().filter(|c| c.running).collect();
    if act.is_empty() {
        println!("no compositor detected");
    }
    for c in &act {
        match compositor_effects::find_config(c) {
            Some((p, _)) => println!("{} running, config: {p}", c.name),
            None => println!("{} running, no config found", c.name),
        }
    }
    println!("--- effects ---");
    for (k, v) in compositor_effects::report() {
        println!("{k}: {v:?}");
    }
}
