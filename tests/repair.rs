#![allow(clippy::needless_range_loop)]
use plato_mythos_bridge::kintsugi_health::HealthReport;
use plato_mythos_bridge::kintsugi_health::HealthStatus;
use plato_mythos_bridge::palaver_consensus::RoomConfig;
use plato_mythos_bridge::*;

fn rng(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

#[test]
fn codec_round_trips_signed_values() {
    let q = QuipuTile::new(2);
    let mut s = 3;
    let mut values = vec![-3.5, -0.01, 0.0, 9.0e12];
    values.extend((0..500).map(|_| ((rng(&mut s) % 2_000_001) as i64 - 1_000_000) as f64 / 100.0));
    let cord = q.encode_tiles(&values).unwrap();
    assert_eq!(q.decode_tiles(&cord).unwrap(), values);
}

#[test]
fn checksum_sees_two_values_swapped() {
    let q = QuipuTile::new(0);
    let mut cord = q.encode_tiles(&[12.0, 34.0]).unwrap();
    cord.knots.swap(0, 1);
    assert!(q.decode_tiles(&cord).is_err());
}

#[test]
fn mirror_looks_at_every_pair() {
    let d = SymmetryDetection::new(0.0);
    let text = format!("{:?}", d.detect_metric_symmetry(&[1.0, 2.0, 9.0, 1.0]));
    let mirror = text
        .split("Mirror {")
        .nth(1)
        .unwrap()
        .split("strength: ")
        .nth(1)
        .unwrap();
    let strength: f64 = mirror.split(' ').next().unwrap().parse().unwrap();
    assert!(strength < 0.9, "{strength}");
}

#[test]
fn faults_do_not_raise_the_score() {
    let report = |status| HealthReport {
        component: "c".into(),
        status,
        message: String::new(),
        metric_value: None,
    };
    let mut faulted = KintsugiHealth::new();
    let mut healthy = KintsugiHealth::new();
    for _ in 0..20 {
        faulted.health_as_repair(&report(HealthStatus::Faulted));
        healthy.health_as_repair(&report(HealthStatus::Healthy));
    }
    assert!(faulted.system_beauty().unwrap() < 0.2);
    assert_eq!(healthy.system_beauty(), Some(1.0));
}

#[test]
fn not_a_number_never_counts_as_agreement() {
    let mut c = PalaverConsensus::create_consensus(0.1);
    for v in [f64::NAN, 5.0] {
        let mut cfg = RoomConfig::new("r".into());
        cfg.set("k", v);
        c.add_room("r".into(), cfg);
    }
    let text = format!("{:?}", c.negotiate(5));
    assert!(!text.contains("converged: true"), "{text}");
}

#[test]
fn memory_of_nothing_is_not_health() {
    assert!(!format!("{:?}", GriotMemory::new(0.1).system_health()).starts_with("1"));
    let mut m = GriotMemory::new(f64::NAN);
    m.record("r", "a".into());
    m.record("r", "a".into());
    m.record("r", "b".into());
    m.record("r", "c".into());
    assert!(m.room("r").unwrap().tradition_score() < 0.99);
}

#[test]
fn shortest_path_matches_brute_force() {
    fn walk(e: &[(usize, usize, f64)], at: usize, seen: u32, cost: f64, best: &mut Vec<f64>) {
        if cost < best[at] {
            best[at] = cost;
        }
        for &(a, b, w) in e {
            for (x, y) in [(a, b), (b, a)] {
                if x == at && seen & (1 << y) == 0 {
                    walk(e, y, seen | 1 << y, cost + w, best);
                }
            }
        }
    }
    let mut s = 5;
    for _ in 0..200 {
        let mut g = SonglineGraph::new();
        let mut edges: Vec<(usize, usize, f64)> = Vec::new();
        for a in 0..6 {
            for b in a + 1..6 {
                if rng(&mut s).is_multiple_of(3) {
                    let w = (rng(&mut s) % 100) as f64;
                    let _ = g.add_edge(a.to_string(), b.to_string(), w);
                    edges.push((a, b, w));
                }
            }
        }
        // Travel one edge backwards: both directions must get cheaper.
        if let Some(e) = edges.first_mut() {
            g.record_traversal(&e.1.to_string(), &e.0.to_string());
            e.2 /= 2.0;
        }
        let mut best = vec![f64::INFINITY; 6];
        walk(&edges, 0, 1, 0.0, &mut best);
        for t in 1..6 {
            match SonglineNavigation::find_tile_path(&g, "0", &t.to_string()) {
                None => assert!(best[t].is_infinite()),
                Some(p) => {
                    let got: f64 = p
                        .windows(2)
                        .map(|w| {
                            let (a, b): (usize, usize) =
                                (w[0].parse().unwrap(), w[1].parse().unwrap());
                            edges
                                .iter()
                                .find(|e| (e.0, e.1) == (a.min(b), a.max(b)))
                                .unwrap()
                                .2
                        })
                        .sum();
                    assert_eq!(got, best[t], "{edges:?} {p:?}");
                }
            }
        }
    }
}
