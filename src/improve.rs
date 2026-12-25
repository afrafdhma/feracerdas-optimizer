use crate::routing::{Load, Plan, Problem};

#[derive(Clone, Copy)]
pub struct Window {
    pub open: f64,
    pub close: f64,
}
impl Problem {
    fn on_time(&self, route: &[usize], windows: &[Window], speed: f64) -> bool {
        let mut clock = 0.;
        let mut at = 0usize;
        for &s in route {
            clock = (clock + self.distances[at][s + 1] * 60. / speed).max(windows[s].open);
            if clock > windows[s].close {
                return false;
            }
            at = s + 1;
        }
        true
    }
    pub fn scheduled(&self, windows: &[Window], speed: f64) -> Result<Plan, &'static str> {
        if windows.len() != self.stops.len()
            || !speed.is_finite()
            || speed <= 0.
            || windows.iter().any(|w| {
                !w.open.is_finite() || !w.close.is_finite() || w.open < 0. || w.close < w.open
            })
        {
            return Err("jendela waktu atau kecepatan tidak valid");
        }
        let mut pending: Vec<_> = (0..self.stops.len()).collect();
        let mut routes = Vec::new();
        for &cap in &self.fleet {
            let mut route = Vec::new();
            let mut used = Load { kg: 0., m3: 0. };
            let mut clock = 0.;
            let mut at = 0usize;
            while let Some((i, &stop)) = pending
                .iter()
                .enumerate()
                .filter(|(_, s)| {
                    let j = **s;
                    used.plus(self.stops[j].load).fits(cap)
                        && clock + self.distances[at][j + 1] * 60. / speed <= windows[j].close
                })
                .min_by(|(_, a), (_, b)| {
                    self.distances[at][**a + 1].total_cmp(&self.distances[at][**b + 1])
                })
            {
                clock =
                    (clock + self.distances[at][stop + 1] * 60. / speed).max(windows[stop].open);
                used = used.plus(self.stops[stop].load);
                pending.remove(i);
                route.push(stop);
                at = stop + 1;
            }
            routes.push(route)
        }
        Ok(Plan {
            routes,
            unassigned: pending,
        })
    }
    pub fn improve(&self, plan: &mut Plan, windows: &[Window], speed: f64) {
        for route in &mut plan.routes {
            let mut best = self.length(route);
            for i in 0..route.len() {
                for j in i + 1..route.len() {
                    let mut candidate = route.clone();
                    candidate[i..=j].reverse();
                    let distance = self.length(&candidate);
                    if distance + 1e-9 < best && self.on_time(&candidate, windows, speed) {
                        *route = candidate;
                        best = distance
                    }
                }
            }
            for i in 0..route.len() {
                for j in 0..route.len() {
                    if i == j {
                        continue;
                    }
                    let mut candidate = route.clone();
                    let stop = candidate.remove(i);
                    candidate.insert(j, stop);
                    let distance = self.length(&candidate);
                    if distance + 1e-9 < best && self.on_time(&candidate, windows, speed) {
                        *route = candidate;
                        best = distance
                    }
                }
            }
        }
    }
}
#[test]
fn respects_deadline_and_distance() {
    use crate::{routing::Stop, Location};
    let origin = Location {
        latitude: 0.,
        longitude: 0.,
    };
    let load = Load { kg: 1., m3: 1. };
    let p = Problem::new(
        origin,
        [0.3, 0.1, -0.1, 0.2]
            .map(|x| Stop {
                point: Location {
                    longitude: x,
                    ..origin
                },
                load,
            })
            .to_vec(),
        vec![Load { kg: 10., m3: 10. }],
    )
    .unwrap();
    let mut w = [Window {
        open: 0.,
        close: 1440.,
    }; 4];
    w[0].close = 1.;
    let mut plan = p.scheduled(&w, 60.).unwrap();
    let before = p.length(&plan.routes[0]);
    p.improve(&mut plan, &w, 60.);
    assert_eq!(plan.unassigned, vec![0]);
    assert_eq!(plan.routes[0].len(), 3);
    assert!(p.on_time(&plan.routes[0], &w, 60.) && p.length(&plan.routes[0]) <= before + 1e-9);
}
