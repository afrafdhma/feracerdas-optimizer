use kirimcerdas_optimizer::{
    improve::Window,
    routing::{Load, Problem, Stop},
    Location,
};
use std::time::Instant;
fn run(n: usize) -> (f64, f64, f64) {
    let depot = Location {
        latitude: -7.25,
        longitude: 112.75,
    };
    let unit = Load { kg: 1., m3: 0.1 };
    let stops = (0..n)
        .map(|i| Stop {
            point: Location {
                latitude: depot.latitude + (i * 313 % 997) as f64 / 2000.,
                longitude: depot.longitude + (i * 179 % 991) as f64 / 2000.,
            },
            load: unit,
        })
        .collect();
    let start = Instant::now();
    let problem =
        Problem::new(depot, stops, vec![Load { kg: 25., m3: 4. }; n.div_ceil(25)]).unwrap();
    let windows = vec![
        Window {
            open: 0.,
            close: 5000.
        };
        n
    ];
    let mut plan = problem.scheduled(&windows, 45.).unwrap();
    let before = plan.routes.iter().map(|r| problem.length(r)).sum();
    problem.improve(&mut plan, &windows, 45.);
    assert!(plan.unassigned.is_empty());
    (
        start.elapsed().as_secs_f64() * 1000.,
        before,
        plan.routes.iter().map(|r| problem.length(r)).sum(),
    )
}
fn main() {
    println!("# Benchmark optimizer\n\nWindows x64, Rust release. Satu eksekusi per ukuran. Waktu mencakup matriks jarak, heuristik awal, dan perbaikan. Kapasitas 25 titik per kendaraan, distribusi koordinat deterministik. Ulangi dengan `cargo run --release --example benchmark` dari optimizer/.\n\n| Titik | Durasi (ms) | Awal (km) | Akhir (km) |\n|---:|---:|---:|---:|");
    for n in [50, 200, 1000] {
        let (ms, before, after) = run(n);
        println!("| {n} | {ms:.3} | {before:.3} | {after:.3} |")
    }
}
#[test]
fn small_case() {
    let (_, before, after) = run(8);
    assert!(after <= before);
}
