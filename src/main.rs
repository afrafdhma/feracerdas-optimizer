use kirimcerdas_optimizer::{
    improve::Window,
    routing::{Load, Problem, Stop},
    Location,
};
use serde::Deserialize;
use std::io::Read;
use tiny_http::{Header, Method, Response, Server};

#[derive(Deserialize)]
struct Input {
    depot: [f64; 2],
    stops: Vec<Destination>,
    vehicles: Vec<[f64; 2]>,
    speed: f64,
}
#[derive(Deserialize)]
struct Destination {
    point: [f64; 2],
    load: [f64; 2],
    window: [f64; 2],
}
fn point(pair: [f64; 2]) -> Location {
    Location {
        latitude: pair[0],
        longitude: pair[1],
    }
}
fn load(pair: [f64; 2]) -> Load {
    Load {
        kg: pair[0],
        m3: pair[1],
    }
}
fn optimize(data: &[u8]) -> Result<String, &'static str> {
    let input: Input = serde_json::from_slice(data).map_err(|_| "JSON tidak valid")?;
    if input.stops.len() > 200 || input.vehicles.len() > 200 {
        return Err("maksimal 200 tujuan dan kendaraan");
    }
    let windows = input
        .stops
        .iter()
        .map(|s| Window {
            open: s.window[0],
            close: s.window[1],
        })
        .collect::<Vec<_>>();
    let stops = input
        .stops
        .iter()
        .map(|s| Stop {
            point: point(s.point),
            load: load(s.load),
        })
        .collect();
    let problem = Problem::new(
        point(input.depot),
        stops,
        input.vehicles.into_iter().map(load).collect(),
    )?;
    let mut plan = problem.scheduled(&windows, input.speed)?;
    problem.improve(&mut plan, &windows, input.speed);
    let km: Vec<_> = plan
        .routes
        .iter()
        .map(|route| problem.length(route))
        .collect();
    Ok(
        serde_json::json!({"routes":plan.routes,"distance_km":km,"unassigned":plan.unassigned})
            .to_string(),
    )
}
fn main() {
    let server =
        Server::http(std::env::var("OPTIMIZER_ADDR").unwrap_or_else(|_| "127.0.0.1:8081".into()))
            .expect("optimizer bind");
    for mut req in server.incoming_requests() {
        let (code, body) = if req.method() != &Method::Post || req.url() != "/optimize" {
            (404, "null".into())
        } else {
            let mut body = Vec::new();
            match req.as_reader().take(65537).read_to_end(&mut body) {
                Ok(n) if n <= 65536 => match optimize(&body) {
                    Ok(plan) => (200, plan),
                    Err(e) => (422, serde_json::json!(e).to_string()),
                },
                _ => (413, "null".into()),
            }
        };
        let _ = req.respond(
            Response::from_string(body)
                .with_status_code(code)
                .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()),
        );
    }
}
#[test]
fn one_visit() {
    let result=optimize(br#"{"depot":[0,0],"stops":[{"point":[0,1],"load":[1,1],"window":[0,999]}],"vehicles":[[2,2]],"speed":40}"#).unwrap();
    assert!(result.contains("\"routes\":[[0]]"))
}
