use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use sysinfo::System;
fn mark(p: f32) -> char {
    ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'][(p.clamp(0., 100.) * 0.07).round() as usize]
}
fn run(a: &[String]) -> Result<()> {
    ensure!(
        a.len() == 1 && matches!(a[0].as_str(), "live" | "once" | "json"),
        "see --help"
    );
    let mut sys = System::new();
    sys.refresh_cpu_usage();
    let mut history = [[' '; 40]; 2];
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let values = [
            sys.global_cpu_usage(),
            100. * sys.used_memory() as f32 / sys.total_memory().max(1) as f32,
        ];
        if a[0] == "json" {
            println!(
                "{{\"cpu_percent\":{:.2},\"used_bytes\":{},\"total_bytes\":{}}}",
                values[0],
                sys.used_memory(),
                sys.total_memory()
            );
            return Ok(());
        }
        if a[0] == "live" {
            print!("\x1b[2J\x1b[H")
        }
        println!(
            " P U L S E   /   {:.1} GiB in use",
            sys.used_memory() as f64 / 1073741824.
        );
        for (i, h) in history.iter_mut().enumerate() {
            h.rotate_left(1);
            h[39] = mark(values[i]);
            println!(
                " {} {:5.1}%  {} ",
                ["CPU", "RAM"][i],
                values[i],
                h.iter().collect::<String>()
            )
        }
        if a[0] == "once" {
            return Ok(());
        }
    }
}
#[test]
fn bounds() {
    assert_eq!(mark(-2.), '▁');
    assert_eq!(mark(101.), '█')
}
