use crate::{distance::matrix, Location};

#[derive(Clone, Copy, Debug)]
pub struct Load {
    pub kg: f64,
    pub m3: f64,
}
impl Load {
    fn valid(self) -> bool {
        self.kg.is_finite() && self.m3.is_finite() && self.kg >= 0. && self.m3 >= 0.
    }
    pub fn fits(self, limit: Load) -> bool {
        self.kg <= limit.kg && self.m3 <= limit.m3
    }
    pub fn plus(self, x: Load) -> Load {
        Load {
            kg: self.kg + x.kg,
            m3: self.m3 + x.m3,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Stop {
    pub point: Location,
    pub load: Load,
}
pub struct Problem {
    pub stops: Vec<Stop>,
    pub fleet: Vec<Load>,
    pub distances: Vec<Vec<f64>>,
}
#[derive(Clone, Debug)]
pub struct Plan {
    pub routes: Vec<Vec<usize>>,
    pub unassigned: Vec<usize>,
}
impl Problem {
    pub fn new(depot: Location, stops: Vec<Stop>, fleet: Vec<Load>) -> Result<Self, &'static str> {
        if fleet
            .iter()
            .chain(stops.iter().map(|s| &s.load))
            .any(|l| !l.valid())
        {
            return Err("muatan tidak valid");
        }
        let mut points = vec![depot];
        points.extend(stops.iter().map(|s| s.point));
        Ok(Self {
            distances: matrix(&points)?,
            stops,
            fleet,
        })
    }
    pub fn length(&self, route: &[usize]) -> f64 {
        let mut at = 0;
        let mut sum = 0.;
        for &s in route {
            sum += self.distances[at][s + 1];
            at = s + 1;
        }
        sum + self.distances[at][0]
    }
    pub fn nearest(&self) -> Plan {
        let mut pending: Vec<_> = (0..self.stops.len()).collect();
        let mut routes = Vec::new();
        for &cap in &self.fleet {
            let mut route = Vec::new();
            let mut at: usize = 0;
            let mut used = Load { kg: 0., m3: 0. };
            while let Some((index, &stop)) = pending
                .iter()
                .enumerate()
                .filter(|(_, s)| used.plus(self.stops[**s].load).fits(cap))
                .min_by(|(_, a), (_, b)| {
                    self.distances[at][**a + 1].total_cmp(&self.distances[at][**b + 1])
                })
            {
                pending.remove(index);
                used = used.plus(self.stops[stop].load);
                at = stop + 1;
                route.push(stop)
            }
            routes.push(route)
        }
        Plan {
            routes,
            unassigned: pending,
        }
    }
}
#[test]
fn both_capacity_limits() {
    let origin = Location {
        latitude: 0.,
        longitude: 0.,
    };
    let cap = Load { kg: 5., m3: 2. };
    let stops = [(4., 1.), (2., 1.), (1., 2.), (6., 1.)]
        .map(|(kg, m3)| Stop {
            point: origin,
            load: Load { kg, m3 },
        })
        .to_vec();
    let p = Problem::new(origin, stops, vec![cap; 3]).unwrap();
    let plan = p.nearest();
    assert_eq!(plan.unassigned, vec![3]);
    for route in plan.routes {
        let total = route
            .iter()
            .fold(Load { kg: 0., m3: 0. }, |l, &s| l.plus(p.stops[s].load));
        assert!(total.fits(cap));
    }
}
