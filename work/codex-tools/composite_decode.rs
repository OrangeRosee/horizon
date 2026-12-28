use horizon_assets::model::{CuboidModel, Loader};
use std::{fmt::Write, hint::black_box, time::Instant};

fn input(count: usize) -> String {
    let mut json = String::from(r#"{"loader":"neoforge:composite","children":{"part00000":false"#);
    for i in 0..count {
        write!(json, r#","part{i:05}":{{}}"#).unwrap();
    }
    json.push_str("}}");
    json
}

fn measure(json: &str, count: usize) -> u128 {
    let start = Instant::now();
    let model = black_box(CuboidModel::from_json(black_box(json)).unwrap());
    let elapsed = start.elapsed().as_nanos();
    let Some(Loader::Composite { children, .. }) = model.loader else {
        panic!("lost composite");
    };
    assert_eq!(children.len(), count);
    for (i, (name, _)) in children.iter().enumerate() {
        assert_eq!(name, &format!("part{i:05}"));
    }
    elapsed
}

fn main() {
    measure(&input(512), 512);
    for count in [12_500, 25_000, 50_000] {
        let json = input(count);
        let mut times = [0; 3];
        for sample in &mut times {
            *sample = measure(&json, count);
        }
        times.sort_unstable();
        println!("{count} {}", times[1]);
    }
}
